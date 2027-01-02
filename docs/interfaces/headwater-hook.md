---
id: HW-IFACE-headwater-hook
status: current
status_since: 2026-12-23
summary: "What the engine answers when an agent harness calls it before a prompt, a read or an edit and at the end of a turn. It gives the input, the output for each harness and the exit status."
last_verified: 2027-01-01
title: "headwater hook"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
relations:
  governs:
    - engine/crates/cli/src/hook.rs
    - engine/crates/cli/harness/hooks/**
    - engine/crates/cli/tests/hook_verb.rs
    - engine/crates/cli/tests/init_hooks.rs
  traces_to:
    - HW-DR-0077
    - HW-DR-0189
    - HW-DR-0209
---

# headwater hook

## Synopsis

    headwater hook intent
    headwater hook read
    headwater hook write
    headwater hook touch [collect]
    headwater hook review

The command reads the JSON payload of an agent harness on standard input, and it answers one moment of the work. [`headwater init --harness`](headwater-init.md#the-harness-step) writes the entries that call it.

## Description

**A harness calls the verb, and a person does not.** The word after `hook` names the moment. The verb never takes the moment from the payload, so the entry alone decides which answer runs.

**The verb has no answer of its own.** Each moment reads its facts from a verb that ships: `route`, `explain`, `derived`, `check` or `json`. So the verb is a second caller of one answer, and not a second answer. [HW-DR-0077](../decisions/0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md) rules this in its amendment of 2026-12-23. Each of those calls uses the binary that the entry called.

| Moment | Event that calls it | What it does |
|---|---|---|
| `intent` | `UserPromptSubmit` | Routes the prompt of a person, and gives the agent the pointers to the documents that govern the task. Records the base revision of the session. |
| `read` | `PreToolUse` on `Read` | Names the documents that govern the path, before the agent reads it. Says when the path is a document that is not in force. Records the base revision of the session where no earlier moment did. |
| `write` | `PreToolUse` on `Write` and `Edit` | Refuses a raw write of a new document, and names `headwater new`. On each other edit, it names the documents that the edit affects. |
| `write` | `PostToolUse` on `Write` and `Edit` | Names each governing edge that the edit left suspect. |
| `touch` | `PreToolUse` on `Write` and `Edit` | Records the path for the review at the end of the turn. Records the base revision of the session where no earlier moment did. |
| `review` | `Stop` | Runs `headwater check --strict` and blocks the turn on a finding in a file that the session wrote. It also names each changed file whose governing document did not change. |

**The intent moment** answers only a prompt that a person wrote. It is silent when the route has no pointer. When the engine is outside the range that `.headwater/taxonomy.yml` asks for, it prints the line of the engine about the range first. It prints the same line when the engine does not have the build label that the file asks for.

**The intent, read and touch moments also record the base revision of the session** ([#2652](https://github.com/headwater-ai/headwater/issues/2652)). The base revision is the commit that `HEAD` names at the first of these moments that can record it. That moment writes it once, and a later moment of the session does not move it. A linked work tree has a `HEAD` of its own. So the session has one record for each work tree where one of these moments ran. A record that is older than its linked work tree is not a record of it. So a work tree that is removed and made again under one name gets a new record ([#2757](https://github.com/headwater-ai/headwater/issues/2757)).

**A work tree that the session enters after its last prompt gets its base from `read` or `touch`** ([#2715](https://github.com/headwater-ai/headwater/issues/2715)). No `intent` runs there, so the first Read, Write or Edit in that work tree records the base. The path can be outside the work tree, because the `cwd` of the payload names the work tree. A commit that is older than that first moment is not a change of the session.

**The record changes nothing that a moment prints.** The intent moment records the base for each prompt that names a session, also for a prompt that no person wrote. The read moment records none when the payload names no path. When the payload names no session, or the repository has no commit, or the moment cannot write the file, the moment records nothing. It also says nothing about it.

**The read and write moments mark a governing document that is not in force.** The line of that document ends in the bracket that [`headwater route`](headwater-route.md#description) prints, with the state and the replacement. The moment lists the document all the same, because its edge onto the path is still declared ([HW-DR-0198](../decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md)). A live document gets no bracket.

**The read moment also speaks of the document that the agent reads.** For a path that ends in `.md`, the moment asks `headwater explain` about the document. When the document is not live, the moment prints its path with the same bracket. It says to read the replacement where the bracket names one that is in force. A live document gets no line, and neither does a file that the taxonomy does not type. A read of a path with another ending runs no `explain`.

**The write moment** gives one advisory with up to three parts. On an edit to a source of the lock, it names `headwater taxonomy resolve` and gives the count of the documents that govern the path. For a path that a producer writes, it names the command that rebuilds the path.

**The review moment** does two things, and only the first can stop the turn. It runs `headwater check --strict` when `touch` recorded a path for the session. It then prints each error on a recorded path, and each finding there that a `posture: blocking` control discharges. An engine outside the range that the corpus asks for blocks the turn too. So does an engine without the build label that the corpus asks for. A session with no recorded path gets no check. When the payload says that the harness already blocked this stop, the moment does nothing.

**The review moment also reads the changed paths from git.** A shell command that writes a file calls no `touch` entry, so the record alone does not show that change ([#2611](https://github.com/headwater-ai/headwater/issues/2611)). The changed set is each recorded path, and each path that git reports as changed against the base revision of the session. The intent, read or touch moment recorded that revision. So a change that the session committed before the stop is in the set ([#2652](https://github.com/headwater-ai/headwater/issues/2652)). Git reports a path that is committed after the base, modified, staged or deleted, and a new file that git does not ignore. In a repository with no commit, each file that git does not ignore is in the set. The moment asks `route` one question for the set, and `route` names the documents that govern each path. For each governed path whose document is not in the set, the moment prints one line with the path and the document beside it. A document that is in the set gets no line, because the change already reached it. This advisory never stops the turn, and the person reads it. When the check blocks the turn, the lines are a part of the block message, and the model reads them there.

**The review moment marks a governing document that is not in force.** The moment lists the document as it lists any other, and never leaves it out ([HW-DR-0198](../decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md)). The line ends in the bracket that [`headwater route`](headwater-route.md#description) prints, with the state and the replacement. When a printed line names a document that another one replaced, the advisory adds one instruction, once. It says to leave the replaced document as it is, and to review the replacement unless the bracket says that it is not in force. A draft with no replacement gets the bracket and no added instruction, because the change is still due there. A live document gets no bracket.

**The advisory has two bounds and three limits.** One `route` answers for the first 100 paths of the set. The recorded paths come first, then the changed paths that git tracks, then the new files. The moment gives each path to `route` with `--path`, which reads the path whole ([#2649](https://github.com/headwater-ai/headwater/issues/2649)). So a space stays in the path, as it does for the read and write moments. A first character such as `_` or `@` stays, and a last character such as `~` stays. It prints a line only for a path that it asked about. The advisory gives the count of the paths past the first 100, and it prints that count also when it names no path. It prints 20 lines at most, and then the count of the lines that it did not print. On 2026-12-23, this repository held 1,123 Markdown files under `docs/`. There, one `route` for 100 paths cost 0.8 s of CPU time, and the advisory for 100 governed paths took 1.5 s. A deleted file gets a line for each document that governs it by its exact path. It also gets one for each document that governs it by a pattern that still matches another file. The first limit is in how a document names that path. The file gets no line for a document that names it as a member of a list. [`headwater route`](headwater-route.md) states this limit. The second limit is a session with no record of its base that the moment can use. The moment then reads the set against `HEAD`. So a change that the session committed is not in the set, unless `touch` recorded the path. There is no such record in four conditions. The harness calls no `intent`, `read` or `touch` moment. No such moment of the session could record it: each one came before the hooks were installed, or found no engine or no commit. None of them ran in the linked work tree that the session stops in. The record is empty, or it does not hold the full name of a commit that this repository holds. The third condition includes a session that enters a linked work tree after its last prompt and works there only through shell commands. No entry matches a shell command, so a commit that the session makes there is not in the set. The first moment that can write the record writes it. So a commit that the session made in that work tree before that moment is not in the set. The third limit is a change that the session did not make. A path that was already changed when the session started gets a line. When the session changes the branch or pulls after the base is recorded, each governed path that the other commits changed gets a line too. The two bounds apply to those lines. When git reports a name in UTF-8, the moment reads the whole name, whatever characters it holds and however git prints it ([#2725](https://github.com/headwater-ai/headwater/issues/2725)). A line of the advisory shows each control character of a name as `?`.

**The moment prints no advisory** in each of four conditions. The set is empty. No changed path is governed. Each governing document changed too. The harness already blocked this stop. In the second and the third condition, the moment still prints the count of the paths that it did not ask about. Outside a git work tree there is no changed set, and when git or `route` fails there is no answer. The moment is silent in both conditions, because the commit and the pull request still hold the tree. It is silent also when `hw_local_review` replaces the moment.

**`touch collect` is not a moment.** It removes the record of each session that ended, and nothing calls it automatically.

### The input

The payload is one JSON object. The verb reads these members and ignores each other member:

| Member | Moments that read it |
|---|---|
| `user_input`, or `prompt` | `intent` |
| `hook_event_name` | `read`, `write` |
| `tool_input.file_path`, or `tool_input.path` | `read`, `write`, `touch` |
| `tool_input.command`, the text of a patch | `write`, `touch` |
| `tool_input`, when it is a string: the text of a patch | `write`, `touch` |
| `session_id` | `intent`, `read`, `touch`, `review` |
| `stop_hook_active` | `review` |
| `cwd` | all five, to find the work tree that the session is in |

A payload that is empty, that is not JSON, or that lacks a member gives no output and exit status 0. There are two exceptions. The advisory of `review` is the first, because it reads git and needs no member of the payload. The second is `write` on a payload that it cannot read, and [its section](#the-output-for-a-payload-that-the-verb-cannot-read) states it.

**The verb answers two inputs that release 0.16.1 did not: the string form of `tool_input`, and a payload that `write` cannot read.** The Copilot CLI sends the string form when the model edits with a patch. Release 0.16.1 gave no answer to that form, so it refused no new document in such a patch and recorded no path for the review ([#2576](https://github.com/headwater-ai/headwater/issues/2576)). In a patch of several files, each moment reads the first path alone. A moment takes spaces and tabs off the end of a path that it reads from a patch header. For a file whose name ends in a space or a tab, it therefore answers for the name without them. Other white space, such as a non-breaking space, can stay in the path. Codex also trims the header line before it reads the path.

### The output

The Copilot CLI sets `COPILOT_CLI` in the environment of a hook, and the verb then uses the form of that tool. In each other environment it uses the form of Claude Code, which Codex also reads.

| Moment | Claude Code and Codex | Copilot CLI |
|---|---|---|
| `intent` | plain text on standard output | `{"additionalContext": …}` |
| `read` | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext": …}}` | the same |
| `write`, an advisory | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext": …}}` | the same |
| `write`, a refusal | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason": …}}` | the same |
| `write`, after the edit | `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext": …}}` | the same |
| `touch` | nothing | nothing |
| `review`, a block | plain text on standard error, and exit status 2 | `{"decision":"block","reason": …}` on standard output, and exit status 0 |
| `review`, an advisory | `{"systemMessage": …}` | `{"type":"progress","message": …}` |

The model reads each output of this table, with one exception: the person reads the advisory of `review`. Each output that the model reads at a stop continues the turn, and the advisory must not. Nothing measured what Codex does with a `systemMessage` at a stop, so that cell states the form of Claude Code.

### The output for a payload that the verb cannot read

**When `write` cannot read its payload, it prints one line and the edit goes on.** The owner ruled this on 2026-12-24 ([#2684](https://github.com/headwater-ai/headwater/issues/2684)). Before the ruling, `write` printed nothing, and a new document passed the guard with no sign.

`write` cannot read a payload when [`headwater json count`](headwater-json.md) with no step fails on it. That is input that is not text, a document that does not parse, or a document whose root is a scalar. Examples are empty input, text that is not JSON, and a string that holds one half of a surrogate pair. A payload that parses and lacks a member is not such a payload, and `write` prints nothing for it.

| Moment | Harness | What the verb prints on standard output |
|---|---|---|
| `write` | Claude Code and Codex | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<line>"}}` |
| `write` | Copilot CLI | `{"additionalContext":"<line>"}` |

`<line>` starts with `Headwater: `. It says that the hook could not read the payload and that the edit was not checked. It also says that the hook could not refuse a new document. It holds no text of the payload. The exit status is 0, standard error is empty, and the object never holds a `permissionDecision` member, so this answer denies no edit.

`write` cannot read `hook_event_name` in such a payload, so the payload does not change the object. The entry after an edit tells the verb its event with `HEADWATER_HOOK_EVENT=PostToolUse` on the call. The first object of the table then holds `PostToolUse` in the place of `PreToolUse` ([#2890](https://github.com/headwater-ai/headwater/issues/2890)). [With no engine](#the-output-with-no-engine), the line of that section comes first.

**The `read`, `touch` and `intent` moments print nothing for such a payload.** They run on each read, each edit or each prompt, and only `write` refuses. `touch` then records no path, so the review reads the change from git alone. The `review` moment does what it did before.

### The output when the extension does not load

**A `lib.local.sh` that does not load stops nothing, and each hook says so.** The file does not load when the shell ends with a status other than 0 before the load is complete ([#2605](https://github.com/headwater-ai/headwater/issues/2605)). Examples are a command that fails under `set -e`, a syntax error, and a file that `.` cannot find. An unset variable under `set -u` and an `exit 1` are two more. Before this rule, the entry passed that status on. A 1 denied each edit under the Copilot CLI, and a 2 blocked in each harness.

The entry then prints one line on standard output and exits 0. It does not call the engine, because the verb reads the same file, and `hw_engine` can be in it. When `headwater hook <moment>` runs with no entry, it gives the same output and the same exit status for the same file. This section states one exception, for `write`, below.

| Entry | Claude Code and Codex | Copilot CLI |
|---|---|---|
| `intent` | `<line>` as plain text | `{"additionalContext":"<line>"}` |
| `read`, `touch`, and `write` before the edit | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<line>"}}` | `{"additionalContext":"<line>"}` |
| `write` after the edit | `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"<line>"}}` | `{"additionalContext":"<line>"}` |
| `review` | `{"systemMessage":"<line>"}` | `{"type":"progress","message":"<line>"}` |
| `SessionStart` | `{"systemMessage":"<line>","hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"<line>"}}` | `{"additionalContext":"<line>"}` |

`<line>` names `lib.local.sh`, the hook that did not run, and what to do. It holds no path and no text of the file. No object holds a `permissionDecision` or a `decision` member. The entry has not read the payload. So each `write` entry holds the name of its own event, and the one after an edit gives that name to the verb. A `write` moment that runs with no entry prints the object before the edit.

**What the file prints while it loads reaches nobody.** The entry and the verb drop its standard output and its standard error, whether it loads or not. The diagnostic of the shell is on that stream too. To read it, run `sh` on the file. File descriptor 6 is in use while the file loads, so a file that keeps a descriptor open uses another number.

Five cases are not in this rule:

- A file that ends with status 0 is silent. An `exit 0` on its top level turns each hook off, and it can be deliberate.
- A file whose last command fails, or that ends on `return 1`, loads. The status of the file alone is not a failure. The exception is a file that sets `set -e` and leaves it on. That option ends the shell on the status of the file, so the file does not load and the hook prints the line.
- A file that sets an `EXIT` trap of its own and then fails replaces the trap that prints the line. The entry then ends with the status that this trap leaves.
- `bash` 3.2 ends with status 0 after a syntax error or a missing file under `set -e`. No hook can tell that end from an `exit 0`, so the entry is silent there, and it stops nothing.
- `bash` outside its POSIX mode goes on after a syntax error or a missing file, when the file did not set `-e` first. In its POSIX mode, `bash` 3.2 does the same after most syntax errors. In that mode, `bash` 5.3 does the same after a quote or a `${` that nothing closes. An entry in such a shell also goes on. With no engine, it gives [the output with no engine](#the-output-with-no-engine). With an engine, the verb runs `sh`. When that `sh` stops at the error, as `dash` does, the verb prints the line. When that `sh` is a `bash` that goes on, neither the entry nor the verb prints the line. The error then blocks nothing, and the exit status is 0.

### The entry

Each entry is one line of `sh` that a harness runs. The six entries that call a moment differ in four things only. They are the moment, the line for no engine, the output for an extension that does not load, and the event on the call. Only the `write` entry after an edit names an event there. A seventh entry, on `SessionStart`, calls no moment, and [the output with no engine](#the-output-with-no-engine) states it. An entry that calls a moment does these steps in order:

1. It sets `hw_hooks` to the `.claude/hooks` directory of the project. An entry in `.github/hooks/headwater.json` sets it to the `.github/hooks` directory of the project. An entry of the plugin sets it to the `hooks` directory of the plugin. It sets `hw_root` to `HEADWATER_HOOK_ROOT`, or to the project when that variable has no value. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks -->
2. It reads `lib.local.sh` in that directory, when the file is there. It then takes back `set -e`, which that file can set. The verb reads the file again, and then takes back `set -e`, `set -C` and `set -a`. So none of the three changes an answer of a moment. When the file does not load, the entry stops there, and [its section](#the-output-when-the-extension-does-not-load) states what it prints.
3. It finds the engine. When `lib.local.sh` defines `hw_engine`, that function alone decides. Otherwise the entry uses the `headwater` on the `PATH`. An entry of the plugin first looks in [the folder of engine builds](#the-folder-of-engine-builds) for the build that the repository pins.
4. It runs `headwater hook <moment>`, and passes on the exit status 0 or 2 with the output. An entry in `.github/hooks/headwater.json` sets `HEADWATER_HOOK_FOR=copilot-cli` on that call. So the verb reads the directory that the entry read. The `write` entry on `PostToolUse` sets `HEADWATER_HOOK_EVENT=PostToolUse` on that call, in each file that holds it. So the verb names that event in a line that it prints before it can read the payload. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the hook file that headwater init --harness writes into the repository of an adopter -->
5. When there is no engine, or the engine gives another status, it prints the output of the next section and exits 0.

**An engine that is older than this verb stops nothing.** Release 0.16.1 and each earlier release answer `hook` with exit status 1. Under the Copilot CLI, a hook that fails before an edit denies the edit. So the entry never passes that status on. The moments that ask about a path call `headwater route --path` ([#2649](https://github.com/headwater-ai/headwater/issues/2649)). Release 0.18.0 and each earlier release refuse that option. The `hw_engine` of [the extension](#the-extension-of-a-repository) can find such an engine. Then the read and write moments say nothing about the path, and the review prints no advisory. Each moment still blocks what it blocked before.

### The output with no engine

This section is about an extension that loads or is absent. For one that does not load, [its section](#the-output-when-the-extension-does-not-load) gives the output, with an engine and with none.

The `write` and `review` entries say in one line that the engine did not run. The `intent`, `read` and `touch` entries print nothing, because they run on each prompt, each read or each edit. With no engine, the entry uses only commands that are built into `sh`, so an empty `PATH` causes no error.

**The entry on `SessionStart` says one time that no engine was found.** It does steps 1 to 3 of [the entry](#the-entry), and it never calls the engine. An engine with no such moment could answer 2, and 2 blocks. With an engine, and an extension that loads or is absent, it prints nothing. It does not matter whether that engine has a `hook` verb. With no engine it prints the line and exits 0. The entry has no matcher. So Claude Code runs it when a session starts, resumes or clears, and after a compaction. Each of those opens a context that does not hold the line.

| Entry | Harness | What the entry prints on standard output |
|---|---|---|
| `write`, before the edit | Claude Code and Codex | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"<line>"}}` |
| `write`, after the edit | Claude Code and Codex | `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"<line>"}}` |
| `write`, before and after the edit | Copilot CLI | `{"additionalContext":"<line>"}` |
| `review` | Claude Code and Codex | `{"systemMessage":"<line>"}` |
| `review` | Copilot CLI | `{"type":"progress","message":"<line>"}` |
| `SessionStart` | Claude Code and Codex | `{"systemMessage":"<line>","hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"<line>"}}` |
| `SessionStart` | Copilot CLI | `{"additionalContext":"<line>"}` |

The model reads the line of `write`. The person reads the line of `review`, because each output that the model reads at a stop continues the turn. The person and the model each read the line of `SessionStart`. The entry cannot read the payload with no engine, so each `write` entry holds the name of its own event. Claude Code drops an object that names another event than the one that ran. So with one object for both, the line of the entry after an edit was lost there ([#2890](https://github.com/headwater-ai/headwater/issues/2890)). The Copilot CLI reads the object after the edit and ignores the one before.

`<line>` names the engine that is missing, or the path of an engine that has no `hook` verb. It then says what did not happen, and what to do. For an engine with no such verb, an entry of a repository says to install the release that wrote the hook, or a later one. An entry of [the plugin](#the-entries-of-the-plugin) names no release, because the pin of a repository can refuse it. It says to install an engine that has that verb and that the repository admits. An update of the plugin does not add the verb to the engine. When the repository admits no such engine, the plugin does not fit it. For that case the line also gives [the command that updates the plugin](#what-the-plugin-says-at-the-start-of-a-session).

**The declaration can state where the engine comes from, and the line for no engine then holds that text.** The key is `engine_source`, one top-level line of `.headwater/taxonomy.yml` ([HW-DR-0189](../decisions/0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md)). The entry reads the declaration of `hw_root` with `sh` alone. It reads the first line that starts with `engine_source:` at the first column, and no line that is indented. The line for no engine has three forms:

| What the declaration holds for `engine_source` | What `<line>` says to do |
|---|---|
| Absent, or no declaration | Install Headwater on the `PATH`, with the address of the public repository, or define `hw_engine`. This is the line of release 0.17.0, byte for byte. |
| Present, and the entry can print the value | Install Headwater on the `PATH` or define `hw_engine`, with no address. The last words are "The line engine_source of .headwater/taxonomy.yml in this repository states where its engine comes from:" and then the value. |
| Present, and the entry cannot print the value | The same, with no address and no value. The line names the key and the file, and says that this hook cannot print that value. |

The entry can print a value that is on the line of the key, has at most 200 characters and is not spaces alone. Each character is a letter or a digit of ASCII, a space, or one of `-_./:@+~#,()=?%&`. It goes into the JSON string as it is, and no character of that class needs an escape. The value can be in double quotes or in single quotes. With no quotes it starts with a letter, a digit or one of `/._~(`, and a space and a `#` end it. The entry prints no value that the next line continues. `headwater init --harness` refuses each declaration of the third row, so the author of the line learns of it from the engine ([the source of the engine](headwater-init.md#the-source-of-the-engine)). The `headwater hook` verb prints the same three forms when its own lookup finds no engine. A `hw_no_engine_line` function of [the extension](#the-extension-of-a-repository) replaces all three.

### The extension of a repository

`lib.local.sh` in `.claude/hooks/` can define four functions. [One section](#the-output-when-the-extension-does-not-load) states what occurs when the file does not load. No release writes, edits, removes or refuses that file. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks -->

**A repository that [selects `copilot-cli`](headwater-init.md#one-agent-tool) keeps the file in `.github/hooks/`.** That is the directory of the file that holds its hook entries, so the repository needs no folder with the name of another tool ([#2692](https://github.com/headwater-ai/headwater/issues/2692)). Each selection has one place. An entry in `.github/hooks/headwater.json` and the verb that it calls read `.github/hooks/lib.local.sh`, and they never read the file in `.claude/hooks/`. An entry in `.claude/settings.json` and its verb read `.claude/hooks/lib.local.sh` alone. A symbolic link can make the two JSON files one file. Its entries then have the form of the selection that the step last wrote them for. They read the one place of that selection. The entry tells the verb which of the two directories it read, with `HEADWATER_HOOK_FOR` on the call. So the two agree also when the selection changed and the step did not run yet. The value is the name of a tool and never a path. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks -->

- `hw_engine` prints the path of the engine and returns 0, or returns another status when there is none. The entry calls it before the verb runs. So it can use `hw_hooks` and `hw_root`, and it cannot use another function that Headwater defines.
- `hw_no_engine_line` prints the line for no engine, in place of each form of [the output with no engine](#the-output-with-no-engine). Its first argument says what did not happen. The entry puts the output into a JSON string as it is. So the function prints one line with no `"`, no `\` and no control character. When it prints nothing, the entry prints its own line.
- `hw_local_intent` runs after each route. It reads `input`, `task`, `route`, `skip` and `injected`. Its output and its status reach nobody.
- `hw_local_review` runs in place of the check and the advisory of the `review` moment. When it returns 2, the turn does not end. Each other status ends the turn. Only the status that the function returns decides. The function does not run under a `set -e` of the file, so a command in it that fails does not end it.

### The entries of the plugin

[The agent plugin](headwater-init.md#the-agent-plugin) holds the same entries in `hooks/hooks.json`, and one source makes both forms. Each entry of the plugin does these steps before the steps of [the entry](#the-entry):

1. It finds the project in `HEADWATER_HOOK_ROOT` or `CLAUDE_PROJECT_DIR`, and never in the current directory. The Copilot CLI starts a hook of a plugin in the folder of the plugin.
2. When the project has no `.headwater/taxonomy.yml`, it prints nothing and exits 0. It does the same when `CLAUDE_PLUGIN_ROOT` has no value. The result is the same with an engine, with no engine, and with an engine that has no `hook` verb.
3. When a hook entry in `.claude/settings.json` of the project calls the same moment, it prints nothing and exits 0. So a repository that also commits the harness at that path runs each hook one time. A repository that [selects `copilot-cli`](headwater-init.md#one-agent-tool) holds its entries in `.github/hooks/headwater.json`. When `COPILOT_CLI` has a value, the entry of the plugin does the same for a hook entry in that file. So such a repository also runs each hook one time under the Copilot CLI. The exception is a settings file that [keeps the hook entries](headwater-init.md#one-agent-tool) of an earlier selection. Claude Code does not read that file at its own path. A symbolic link can make `.claude/settings.json` one file with it. Claude Code then reads the entries at the settings path, and the first sentence of this step applies. Without that link, the entry does not read the hook file when `COPILOT_CLI` has no value or an empty one. The hooks of the plugin then run. In a folder that the Copilot CLI does not trust, the tool runs no hook entry of the repository. The entry of the plugin still ends on the file that the repository commits. So no hook runs there. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the settings file of the project that uses the plugin -->
4. It sets `HEADWATER_PLUGIN` to the version of the engine that wrote the plugin.

**The plugin never runs a file of the repository.** A plugin loads in each folder that a person opens, so a script of that folder can come from anybody. So the entry and the verb read `lib.local.sh` in the `hooks` directory of the plugin, and not the one of the project. The four functions of [the extension](#the-extension-of-a-repository) work there as they do in a repository. When that file does not load, each entry gives [the same output](#the-output-when-the-extension-does-not-load) as an entry of a repository.

**The plugin reads three lines of the declaration and runs none.** They are `engine`, `engine_label` and `engine_source`. Each value can come from anybody. The first two select a build of [one folder](#the-folder-of-engine-builds), and they select nothing outside it. The entry on `SessionStart` can also print them, in the class of characters that the text below gives for the pin. An entry of the plugin prints `engine_source` with no engine, as an entry of a repository does. The entry on `SessionStart` also prints it when the engine does not meet the pin. Three things bound that text. They are the character class, the length, and the fixed words before it that say whose text it is. HW-DR-0189 gives the reason for each.

#### What the plugin says at the start of a session

**The entry of the plugin on `SessionStart` also compares the engine and the plugin with the pin.** With no engine, it prints the line of [the output with no engine](#the-output-with-no-engine), as the entry of a repository does. In a repository that pins an engine, that line also names the pin. When the plugin is outside the `engine` range of that pin, the line says that too. A `hw_no_engine_line` of the plugin decides its line alone, and the entry adds neither text to it. When `.claude/settings.json` of the project holds that entry of a repository, the entry of the plugin prints nothing. So a session reads the line one time. A repository that selects `copilot-cli` holds that entry in `.github/hooks/headwater.json`. The entry of the plugin reads that file when `COPILOT_CLI` has a value, as item 3 above states. So a session there also reads the line one time. With an engine, what it compares depends on the pin: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the settings file of the project that uses the plugin -->

| The declaration | The engine that the hooks run | What the entry prints |
|---|---|---|
| states no pin | is of the version of the plugin | nothing |
| states no pin | is of another version | the line that names both versions |
| states a pin | meets each key that the declaration states | nothing, when the plugin also fits. The line of the plugin, when it does not. |
| states a pin | does not meet one of them | the line that names the pin. When the plugin does not fit, the same line says so. |
| states a pin with a key that the entry cannot read | meets each key that the entry can read | the line of the plugin, when the plugin is outside a range that the entry can read. Else the neutral line, when the engine is not of the version of the plugin. |

The version is the answer of `headwater --version`, so the comparison also works with an engine that has no `hook` verb. The label is the answer of `headwater --build-label`. The entry asks for it only when the declaration states a label. The entry compares each key that it can read, and one such key that the engine does not meet gives the line. The entry prints one object and exits 0:

| Harness | What the entry prints on standard output |
|---|---|
| Claude Code | `{"systemMessage":"<line>","hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"<line>"}}` |
| Copilot CLI | `{"additionalContext":"<line>"}` |

**The plugin compares its own version with the pin.** That version is the one of the engine that wrote the folder. So the line comes also when the engine that runs is the right one, or has the version of the plugin ([#2987](https://github.com/headwater-ai/headwater/issues/2987)):

| The declaration | The plugin does not fit when |
|---|---|
| states an `engine` range that the entry can read, with an `engine_label` or with none | its version is outside the range |
| states `engine_label` alone, and the engine that runs has that label | its version is not the version of that engine |
| states `engine_label` alone, and the engine that runs does not have it or gives no version | The entry cannot tell, and it says nothing of the plugin. |
| states a range that the entry cannot read, or a label alone that it cannot read | The entry cannot tell, and it says nothing of the plugin but the neutral line. |

**A label alone names one build, so the version of that build is the version to have.** The plugin records the version of its engine and no build label. So the entry does not see a plugin of the same version that another build wrote.

**The line of the plugin** gives the keys with their values and the version of the plugin. For a label alone, it also gives the version of the engine that has the label. It then gives the command that updates the plugin.

**The command that updates the plugin** is the one of the harness that runs the entry:

| Harness | The command |
|---|---|
| Claude Code | `claude plugin marketplace update` and then `claude plugin update headwater` |
| Copilot CLI | `copilot plugin update headwater` |

Claude Code compares the plugin with its own copy of the marketplace, so the first command brings that copy up to date. Claude Code asks for a restart after the second. Each tool installs the plugin that the marketplace holds, also when that one has a lower version number. So a line that can tell which plugin is right gives the command under a condition. An example is "When the marketplace of this plugin holds a plugin that fits". Until the marketplace holds that plugin, the command does not help. The neutral line cannot tell which plugin is right, so it states no condition. It says that the command gets the plugin that the marketplace holds. A plugin that a person loads from a folder has no marketplace, so this command is not for it. A line that names an engine alone gives no such command, because an update of the plugin does not change the engine.

**The neutral line** is for a pin that the entry cannot compare in full. The cause is a key that it cannot read, a declaration that it cannot open, or a host with no `awk` or no `tr`. The line gives the version of the plugin and the version of the engine. It says that the plugin could not compare the two with every key that can pin an engine. It names no engine to install, because the pin can refuse that engine. With no `awk`, the entry cannot tell whether the repository states a pin. So the neutral line then comes also in a repository that states none. When the two versions are the same text, no neutral line comes.

**The line that names both versions** is for a repository with no pin. It says what to do: install the engine of the plugin, or use the plugin that the engine wrote. The command that updates the plugin comes last.

**The line that names the pin** gives the keys with their values and the version that runs. It gives the label of that engine when the label is the difference. It then says where to put the engine. When the engine that runs is a build that the plugin took from [the folder](#the-folder-of-engine-builds), the line names the place of that build. The `PATH` comes after the folder, so an engine there does not replace it. With an engine from the `PATH`, the line names the `PATH` and the folder. It names the folder also when `HOME` is empty or is not an absolute path, and the plugin then reads only the `PATH`. When the plugin takes no build of the folder for the label, it names the `PATH` alone. That is a label that opens with a dot, a label that holds `..`, or an `engine_label` that the entry cannot read. When `lib.local.sh` of the plugin defines `hw_engine`, the line names no place and says to correct that function. When the plugin is outside the range, the sentences of the plugin come next. The last text is the value of `engine_source`, after the words that say whose text it is. With no such key, it is the address of the public releases. When the entry cannot print that value, the line names the key and the file. The entry prints a value of the pin that has at most 200 characters. Each one is a letter or a digit of ASCII, a space, or one of `-.<>=`. In place of a value that it does not print, the line names the key and the file.

### The folder of engine builds

**A person can keep more than one build of the engine on one host.** Two repositories can pin two builds, and one `PATH` finds one of them. So the plugin takes the build that each repository pins from one folder of the person ([#2986](https://github.com/headwater-ai/headwater/issues/2986)):

| Build | Path |
|---|---|
| of a version | `~/.local/share/headwater/engines/versions/<version>/headwater` |
| with a build label | `~/.local/share/headwater/engines/labels/<label>/headwater` |

`~` is the value of `HOME`. When `HOME` is empty or is not an absolute path, the plugin reads no folder. No variable and no key moves the folder. On Windows, the file is `headwater.exe`. The `sh` of Git for Windows makes a relative `HOME` absolute before the plugin reads it, so the plugin cannot refuse one there. The step that writes the plugin does not make the folder, and the plugin never writes there.

**To put a release there**, give the installer the version two times. A folder name is the version with no `v`:

```sh
curl -fsSL https://headwater.tools/install.sh |
  HEADWATER_VERSION=v0.22.0 HEADWATER_INSTALL_DIR="$HOME/.local/share/headwater/engines/versions/0.22.0" sh
```

**To put a build with a label there**, make the folder and copy the executable into it. The name of the folder is the text that `headwater --build-label` prints, so a build with the label `acme-r3` is `~/.local/share/headwater/engines/labels/acme-r3/headwater`.

**Each hook entry of the plugin and [its MCP server](headwater-init.md#the-agent-plugin) select the engine by one rule.** The first line that applies decides:

1. When `hooks/lib.local.sh` of the plugin defines `hw_engine`, that function alone decides.
2. When the declaration states `engine_label`, the build in `labels/` with that name is the one. The comparison is exact, with the case. The plugin takes no build of `versions/` for such a repository.
3. When the declaration states `engine` alone, the plugin reads the names in `versions/`. It takes the highest version that the range admits, in the order of SemVer. So `0.10.0` is above `0.9.0`. A pre-release is taken only when the range names one of the same three numbers. A name that is no version is not read.
4. When no line above gives a build, the plugin takes the `headwater` on the `PATH`. That is also the case in a repository that pins nothing.

A build is a file named `headwater` that the person can run. The plugin trusts the name of the folder that holds it, and the entry on `SessionStart` compares the answer of the engine with the pin.

**A pin is compared with names, and it is never a path.** The plugin lists the names in the folder and compares each one with the pin. The path that runs is made of a name that was listed. A label with a `/` or a character of a shell equals no name. The plugin also refuses a label that holds `..`, such as `a..b`, when a build in the folder has that name. So the plugin opens and runs nothing in the folder for such a label. The engine accepts `a..b` as a label, so give another label to a build that the plugin must find. The `headwater` on the `PATH` then runs, as line 4 says. A name that opens with a dot is not listed, so a label that opens with a dot selects nothing. The entry on `SessionStart` still compares a label of these two forms with the label of the engine, and the line names it. [HW-DR-0209](../decisions/0209-a-pin-of-the-engine-is-matched-with-the-names-in-one-folder-of-builds-and-is-never-a-path.md) is the decision.

**The plugin reads each key as one line, with no YAML reader.** It reads one form: a plain key at the first column, its colon, a space, and the value on that line. The value can have one pair of quotes, and more spaces or tabs can stand before it. The plugin reads no other form. So it does not read a key in quotes, `? key`, a key with a space before its colon, or a key that stands two times. It does not read a tab directly after the colon, a block scalar, or an escape in double quotes. It does not read a value on the next line, or one that the next line continues. It also does not read a range with a `+`, or with a comparator that the engine refuses. Such a value selects no build. With an engine, it alone gives no line at the start of a session that names the pin. The engine reads the declaration with its own reader. It compares itself with a pin in each form that it accepts, and it states a mismatch itself. A label that does not read does not leave the choice to the range.

**The program that compares the pin is `hooks/engine.awk` of the plugin.** Each entry and the server read it with `tr` and give it to `awk`, so it also works with the line ends of Windows. When that file is absent, the plugin selects no build of the folder. The program is not in the command of an entry, because the `sh` of Git for Windows cuts a command at about 8,190 bytes.

An entry of a repository does not read this folder. It uses `hw_engine` or the `PATH`. The skills and the agent of the plugin call the engine on their own, and they do not read the folder either.

## Preconditions

`sh`, `git`, `awk`, `sed`, `cat` and `tr` are on the `PATH`. When one is absent, the moment that needs it gives no answer and the harness continues. With no `awk` or no `tr`, the plugin selects no build of [the folder](#the-folder-of-engine-builds). On Windows, Git for Windows supplies all six.

## Options

| Option | What it does |
|---|---|
| `intent`, `read`, `write`, `touch`, `review` | Names the moment. Exactly one is necessary. |
| `collect` | After `touch`, removes the record of each session that ended, and reads no payload. |
| `--root <path>` | Accepted for the global parser. The verb finds the repository from the payload and the environment. |
| `--no-color` | Accepted and does nothing, because no moment prints color. |
| `--no-banner` | Accepted and does nothing, since only the root help screen prints a masthead. |

## Exit status

**0** when the moment has an answer, when it has none, and when the verb fails by itself. A host with no `sh` is such a failure, and so is a `lib.local.sh` that does not load.

**2** when the `review` moment blocks the turn under Claude Code or Codex. It is the one status of this binary other than 0 and 1, because the harness defines it.

**1** when the word after `hook` is absent or names no moment, or when the word after `touch` is not `collect`. No payload causes this status.

## Environment

| Variable | What it does |
|---|---|
| `CLAUDE_PROJECT_DIR` | The project, where the verb looks for `.claude/hooks/lib.local.sh` or `.github/hooks/lib.local.sh` when `HEADWATER_PLUGIN` has no value. With no value, that is the current directory. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks --> |
| `HEADWATER_HOOK_ROOT` | The repository to answer for, in place of the work tree that `cwd` names. |
| `HEADWATER_HOOK_FOR` | With the value `copilot-cli`, the verb looks for `lib.local.sh` in `.github/hooks/` of the project. With each other value and with none, it looks in `.claude/hooks/`. An entry in `.github/hooks/headwater.json` sets it on its call of the verb. The verb does not read it when `HEADWATER_PLUGIN` has a value. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks --> |
| `HEADWATER_HOOK_EVENT` | With the value `PostToolUse`, the `write` moment names that event in each line that it prints before it can read the payload. With each other value and with none, it names `PreToolUse`. The verb never prints the value. The `write` entry on `PostToolUse` sets it on its call of the verb. No other moment reads it. |
| `HEADWATER_PLUGIN` | With a value, the verb runs for [the agent plugin](#the-entries-of-the-plugin). It looks for `lib.local.sh` in the `hooks` directory of `CLAUDE_PLUGIN_ROOT`, and never in the project. Without `CLAUDE_PLUGIN_ROOT`, it gives no answer. |
| `CLAUDE_PLUGIN_ROOT` | The folder of the plugin. The verb reads it only when `HEADWATER_PLUGIN` has a value. |
| `HOME` | The person's directory, which holds [the folder of engine builds](#the-folder-of-engine-builds). Only the plugin reads it for that. With no value, and with a value that is not an absolute path, the plugin selects no build. |
| `COPILOT_CLI` | With a value, selects the output form of the Copilot CLI. An entry of the plugin then also reads `.github/hooks/headwater.json` of the project. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the hook file that headwater init --harness writes into the repository of an adopter --> |
| `HEADWATER_JOBS_ROOT` | For `touch collect`, the directory of the harness jobs. The default is `~/.claude/jobs`. |

## Files

| Path | How this verb treats it |
|---|---|
| `.github/hooks/lib.local.sh` | Read as `sh` in place of the file of the next row, when an entry in `.github/hooks/headwater.json` calls the verb. Never written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory of the file that an adopter writes to extend the hooks --> |
| `.claude/hooks/lib.local.sh` | Read as `sh`, when it is there. Never written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file the adopter writes to extend the hooks --> |
| `.headwater/taxonomy.lock` | Read for the list of the sources of the lock. |
| `.headwater/taxonomy.yml` | An entry of the plugin looks for it. It reads the lines `engine` and `engine_label` there, when the folder of the next row is on the host or a session starts. Each entry that prints where the engine comes from reads the line `engine_source`. |
| `~/.local/share/headwater/engines/` | An entry of the plugin lists the names in `versions/` and `labels/`, and runs one build from there. Never written. |
| `.github/hooks/headwater.json` | An entry of the plugin reads it when `COPILOT_CLI` has a value, to find the same moment there. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the hook file that headwater init --harness writes into the repository of an adopter --> |
| `.claude/settings.json` | An entry of the plugin reads it, to find the same moment there. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the settings file of the project that uses the plugin --> |
| `headwater-session/<session>/touched` in the common git directory | Written by `touch`, read by `review`, removed by `touch collect`. |
| `headwater-session/<session>/base` in the common git directory | The base revision of the session in the main work tree: one line with the full name of a commit. Written once by `intent`, `read` or `touch`, read by `review`, removed by `touch collect`. |
| `headwater-session/<session>/base.<name>` in the common git directory | The same record for the linked work tree that git names `<name>`. A moment that records or reads the base removes a record that is older than the work tree. |

## See also

[`headwater init`](headwater-init.md#the-harness-step) writes the entries, and removes the scripts that an earlier release wrote.

[AI integration](../spec/ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind) states what a hook can and cannot hold.

[`headwater json`](headwater-json.md) reads the members of the payload.
