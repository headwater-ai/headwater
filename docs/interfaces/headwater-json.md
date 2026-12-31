---
id: HW-IFACE-headwater-json
status: current
status_since: 2026-09-06
summary: "How one member of the JSON object on standard input reaches a caller, and the one answer that stands for every way a read reaches no scalar."
last_verified: 2026-12-31
title: "headwater json"
relations:
  governs:
    - to: [engine/crates/cli/src/json_words.rs, engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
      verified_revision: sha256:f4fd585d419215998769f7e573dfb30423d38d8f262b7b49e67e3975f3590a8d
    - to: engine/crates/yaml/src/json.rs
      verified_revision: sha256:14e8e2ae87905a6006432469efb37fd0abb7e1b1126e88fdff01d637f839df38
---

# headwater json

## Synopsis

    headwater json field <key>...
    headwater json count [<key>...]
    headwater json list [<key>...]
    headwater json quote

The command reads one JSON object on standard input. `field` and `count` write one line to standard output. `list` writes one line for each scalar that it reaches. `quote` writes one JSON string literal with no newline after it.

## Description

`headwater json` reads no corpus. A harness hands a hook one JSON object on standard input. A hook that read it alone would need an interpreter that nothing else in a session requires. [HW-DR-0055](../decisions/0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md) rules that the engine answers this. [`headwater hook`](headwater-hook.md) is the caller.

`field` takes a path of steps, outermost first, and prints the member at the end of it. A step is a key into an object or a decimal index into an array, counted from 0. `headwater json field tool_input file_path` prints the `file_path` member of the `tool_input` member. `headwater json field related 0 target` prints the `target` member of the first element of the `related` array. An index is one or more ASCII digits `0` to `9` and nothing else. A sign, a space, a `0x` prefix and an empty step reach nothing. A leading zero gives the same number, so `00` is the first element. An index past the last element reaches nothing, and so does an index too large for the platform to hold. A string arrives with its escapes resolved, a number as it was written, and a boolean as `true` or `false`.

JSON writes a character outside the basic plane as two `\u` escapes, a high surrogate and then a low surrogate. `field`, `count` and `list` read that pair as the one character, in a value and in a key. Each letter case of the hexadecimal digits reads the same. `"\ud83d\ude80"` arrives as `🚀`. Half of a pair stands for no character, so the verb refuses the whole document. A half is a high surrogate with no low surrogate directly after it, or a low surrogate with no high surrogate directly before it. A pair in one member does not change the read of a different member. A half in one member refuses the read of every member. An escaped backslash starts no escape, so `"\\ud83d"` arrives as a backslash and the five characters after it.

`count` prints how many elements the array or the object at that path holds. It is the read `field` cannot do. An empty array and an absent member both give a caller nothing back through `field`, and they are different facts about a message.

`count` with no step counts the members of the root. It prints `0` for `{}` and for `[]`. It fails, as for any path, when the document does not parse or when the root is a scalar. The `write` moment of [`headwater hook`](headwater-hook.md#the-output-for-a-payload-that-the-verb-cannot-read) uses this read to learn whether it can read its payload. It reads the exit status alone, and never standard error.

`list` prints every scalar below the member at that path, one line for each, in the order of the document. A line holds each step from that member to the scalar, and then the value. One tab separates each part from the next. `headwater json list related` prints `0`, a tab, `target`, a tab and the value for the `target` member of the first element of `related`. The value has the text that `field` prints for it. A step or a value can hold a character that the line needs for itself. `list` therefore writes a backslash as `\\`, a tab as `\t`, a newline as `\n` and a carriage return as `\r`. One scalar is thus always one line, and the last tab of a line always precedes the value.

`list` prints no line for a null, because `field` gives nothing for one. It prints no line for an empty array or an empty object. When the path reaches an array or an object with no scalar below it, standard output is empty and the exit status is 0. `list` with no step reads the root. It fails where `count` fails. A caller that needs more than one value of a document reads them all with one `list`. The document is then parsed one time ([#2602](https://github.com/headwater-ai/headwater/issues/2602)).

`quote` reads standard input whole and writes it back as one JSON string literal. A caller needs it to put a path or a report inside the object it writes to a harness. It reads text and not JSON, so it resolves no escape. The six characters `\ud83d` on standard input are an escaped backslash and five characters in the literal.

The reader is the YAML loader of this engine, because JSON is a subset of the YAML 1.2 core schema that the loader implements. A `\u` escape of that loader names a code point, so it refuses a surrogate. `field`, `count` and `list` therefore put the character in the place of each surrogate pair before the loader reads the document. They do this only inside a double-quoted string, and they change no other escape. The writer is the one that every JSON this engine emits is written with.

## Preconditions

Standard input carries one JSON document and is text. The verb reads it to the end, so a caller that holds the stream open holds the verb open.

## Options

| Option | What it does |
|---|---|
| `<key>...` | The path to the member, outermost first. A step into an array is a decimal index of ASCII digits only. `field` requires at least one. `count` and `list` with none read the document on standard input itself. |
| `--root <path>` | Accepted for the global parser. This verb reads nothing under it. |
| `--no-color` | Force plain text on both streams. The artifact carries no color at any setting, and the account on standard error does. |
| `--no-banner` | Accepted and does nothing, since only the root help screen prints a masthead. |
| `--wide` | Refused. This verb renders no help of its own. |

## Exit status

**0** when the read reaches a scalar for `field`, an array or an object for `count` and for `list`, or text for `quote`. The artifact is on standard output and standard error is empty.

**1** when the read reaches nothing. One answer stands for six states. They are a document that does not parse, and a step of the path that the member cannot take. A key into an array, an index past the end of an array, and any step into a scalar are all that second state. The other four are an absent key, an array, an object, and a null. Standard output is empty and standard error names the path. A caller that told the six apart would act on the shape of a message it did not write.

One cause of the first state has a sentence of its own. The document can hold a `\u` escape that is half of a surrogate pair. Standard error then names that escape as it was written, and it says that the escape is half of a surrogate pair. It does not name the path. The exit status is 1 and standard output is empty, as in every other case. A caller that reads the status therefore cannot tell this cause from the six states. The sentence is for the person who reads standard error.

**1** when standard input is not text, when a second word is absent, and when `field` is given no key. A second word this verb does not carry is refused the same way.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

No environment variable reaches this verb. `NO_COLOR` and `HEADWATER_NO_BANNER` reach the global parser as they do for every verb.

## Files

None. The verb reads standard input and writes standard output, and it opens no file under the repository root.

## See also

[HW-DR-0055](../decisions/0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md) rules why a verb answers a wire format and an interpreter does not.

[AI integration](../spec/ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind) carries the hook contract, whose third term this verb answers to.

[`headwater route`](headwater-route.md) writes the document that the intent position reads back through this verb.
