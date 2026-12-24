---
id: HW-DR-0189
status: current
status_since: 2026-12-23
summary: "`engine_source` in `.headwater/taxonomy.yml` states where the engine of a repository comes from. A hook entry with no engine reads that line with `sh` alone and prints it in place of the public address. `init --harness` refuses a value that the entry cannot print."
last_verified: 2026-12-23
title: "The consumer declaration states where the engine comes from, and a hook entry reads that one line with no engine"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0188
    - HW-DR-0185
    - engine/crates/cli/tests/hook_verb.rs
---

# The consumer declaration states where the engine comes from, and a hook entry reads that one line with no engine

## Context

A hook entry of `headwater init --harness` is one line of `sh`. When it finds no engine, the `write` entry and the `review` entry say so in one line. [The contract of the verb](../interfaces/headwater-hook.md#the-output-with-no-engine) states that line. In release 0.17.0 the line told the reader to install Headwater from one fixed address, the public repository.

[#2613](https://github.com/headwater-ai/headwater/issues/2613) reports what that does in a repository that pins its engine. One adopter builds the engine from a fork at a commit that it records. A person who clones that repository on a host with no engine reads the line and installs the public release. That engine is not the pinned one, and its answers can differ from the answers the repository expects. The adopter could replace the line with a `hw_no_engine_line` function in `lib.local.sh`, and the entry of 0.17.0 honored that function. The plugin never reads that file of a repository, so a plugin session had no such route.

The declaration had no key for this fact. [The specification part on distribution](../spec/distribution-and-federation.md#consuming) already lets a shell read a top-level line of the declaration. The `engine` key is one line, so that an installer can read it before any engine exists. [HW-DR-0188](0188-the-consumer-declaration-names-one-policy-file-and-the-harness-step-writes-its-path-and-never-opens-it.md) is the nearest precedent. It added `harness_policy`, and it settled that a key of the declaration that carries a promise takes a record. [HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) rules that a key that starts with `x-` belongs to the adopter, so the engine can read no such key.

The same issue asks for one more thing. With no engine, the `intent`, `read` and `touch` entries print nothing, so a session learned of the missing engine only at its first edit. The adopter had written a hook of its own for the start of a session.

## Decision

**The key is `engine_source`, one top-level line of `.headwater/taxonomy.yml`.** Its value is one line of text: an address, a command, or a sentence that says where to ask. The key is not a member of `engine`, because `engine` is a scalar range that the installer and two actions read with `sed`. The key does not start with `harness`, because it states a fact about the engine of the repository. The `harness` and `harness_policy` keys are read by one step alone, and an installer can read this key later. The name can change only before the first release that carries it, as HW-DR-0188 rules for its key.

**A hook entry reads the line with commands that are built into `sh`, and with no engine.** The entry has no YAML reader. It reads the first line that starts with `engine_source:` at the first column, in the declaration of the project root. It reads no line that is indented, so a key under `corpus` and a line of a block scalar are not the key. It drops one byte order mark at the start of the file and one carriage return at the end of the line. It then takes the value in one of three forms:

- A value in double quotes or in single quotes is the text between the first pair. After the pair, only spaces and a comment can follow.
- A value with no quotes starts with a letter, a digit, or one of `/._~(`. A space and a `#` open a comment and end the value. Spaces at the end are not part of the value. A colon before a space, or at the end, is not permitted, and `~` and `null` are no value.
- When the next line that is not empty and not a comment is indented, YAML reads that line as more of the value. The entry prints one line, so it prints no part of that value.

**The value has a character class and a length.** Each character is a letter or a digit of ASCII, a space, or one of `-_./:@+~#,()=?%&`. The value has at most 200 characters. It is not empty, and it is not spaces alone, because a line that ends after the colon tells the reader nothing. The entry puts the line into a JSON string as it is, with no program that can escape it. No character of the class needs an escape, so the object of each harness still parses. A quote, a backslash, a backtick, a `$`, an angle bracket and each character outside ASCII are outside the class.

**The line for no engine has three forms.** Each form says what did not happen, and tells the reader to install Headwater on the `PATH` or to define `hw_engine`.

| `engine_source` in the declaration | The line |
|---|---|
| Absent, or no declaration | The line of release 0.17.0, with the public address, byte for byte. |
| Present, and the entry can print the value | No public address. The last words are "The line engine_source of .headwater/taxonomy.yml in this repository states where its engine comes from:" and then the value. |
| Present, and the entry cannot print the value | No public address and no value. The line names the key and the file, and says that the hook cannot print the value. |

The third form is required. A value that the entry cannot print must not give the public address, because that is the defect of #2613 with the key written. A `hw_no_engine_line` function of `lib.local.sh` still replaces the whole line.

**The plugin prints the value too.** [The contract of the verb](../interfaces/headwater-hook.md#the-entries-of-the-plugin) forbids that the plugin runs a file of the repository. A plugin loads in each folder that a person opens. To read one line and print it is not to run it. Three things bound what a hostile declaration can do. The class holds no character that ends the JSON string. The length is at most 200 characters. The words before the value attribute it to the repository, and the value is the last text of the line. So the value is never a sentence in the voice of Headwater. The model reads that line on `write` and at the start of a session, as it reads each other file of the folder. HW-DR-0188 rules that the plugin is one text for every repository. That stays true, because the entry reads the line when it runs and the text of the plugin does not change.

**`init --harness` and `init --harness --check` refuse a value that the entry cannot print.** The step has an engine, and the reader of the hook line has none. So the step reads the key two times: with the YAML loader, and with the same steps as the entry. It refuses the declaration when the entry would print no value, and when the two reads give different text. The second case includes a line at the first column that the loader does not read as the key. The message names the key and the file, and the step writes nothing. A run of another verb does not read the key.

**An entry on `SessionStart` says one time that no engine was found.** A repository commits it with the other entries. The entry of the plugin on that event says the same when the project does not commit one. It finds the engine as each entry does, and it never calls the engine. An engine with no such moment could answer 2 to a call, and 2 blocks. With an engine it prints nothing. With no engine it prints the line above. There, what did not happen is "the hooks of this session check nothing until an engine is installed". The entry has no matcher. So Claude Code runs it at a start, a resume, a clear and a compaction. Each of those opens a context that does not hold the line.

## Consequences

The text of three committed entries moved, and one entry is new. The source of the entry says that its line names no release, so that a settings file does not move at each release. This change moves the line one time. An adopter of release 0.17.0 runs `headwater init --harness` one time after the upgrade. The step knows the six commands of 0.17.0 as its own, replaces three, adds the entry on `SessionStart`, and leaves one entry for each hook. `engine/crates/cli/fixtures/hooks-0.17.0/settings.json` holds what that release wrote.

Three texts read the key in the same way: the entry, `lib.sh` for the verb, and the step. The entry and `lib.sh` hold one reader, and a test compares the two. A table of declarations runs through all three, and the step refuses each row that the entry cannot print. A change to the class or the length changes all three.

The specification part on distribution lists seven further top-level keys, and the engine reads ten in all. The count in the Consequences of HW-DR-0188 was true on its date.

The step refuses some declarations that YAML accepts. A value on the line after the key, a block scalar, and a value with a quote inside it are examples. The remedy is to write the value on the line of the key, in double quotes. The entry cannot read YAML, and a value that the step accepted and the entry printed in part would be worse than a refusal.

The installers do not read the key. `site/install.sh` and the two actions install the public release, and the pattern `^engine:` that they read does not match this key. An installer that follows the key is a later decision.

A repository that states `engine_source` and also defines `hw_no_engine_line` gets the line of the function.

The value is text that anybody can write into a repository, and the model reads it. The bounds above limit its length and its characters, and they do not limit what it says. That is the same trust that a session gives to each file of the folder it opens.
