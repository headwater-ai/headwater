---
id: HW-IFACE-headwater-help
status: current
status_since: 2026-09-06
summary: "How to print the command tree or one verb's help, and the caller errors that return status 1."
last_verified: 2026-08-30
title: "headwater help"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/paint.rs
    - engine/crates/verbs/src/lib.rs
  traces_to:
    - HW-DR-0045
---

# headwater help

## Synopsis

    headwater help [<verb> [<word>]]

The command prints the root help screen when it has no operand. It prints the help for one verb, and for its second word where that word exists.

## Description

`headwater help` reads the command tree that the parser uses. The root screen lists every verb and its summary. A selected node prints its synopsis, description, options and subcommands.

The root screen also prints a masthead above `Usage:`: the binary name and version, a rule, then the existing tagline. A verb's own help page prints none of it. [HW-DR-0045](../decisions/0045-coloring-the-cli-and-where-the-banner-goes.md) rules that the root screen is the only place it appears.

The command does not load the corpus or the taxonomy lock. It answers from the command tree, so it also works from a directory that is not a repository.

`headwater help <verb>` and `<verb> --help` print the same bytes. The `-h` form also prints the same bytes for a verb that accepts the short flag.

## Preconditions

None. The command tree is available in the binary.

## Options

| Option | What it does |
|---|---|
| `<verb>` | Select the top-level verb to describe. Omit it to print the root screen. |
| `<word>` | Select the second word of a grouped verb, such as `taxonomy diff`. |
| `--root <path>` | Accept the repository path for the global parser. Help does not read it. |
| `--wide` | Use the wider help layout. It changes the rendered help width. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead. It is accepted here and does nothing beyond the root screen, since only the root screen prints one. |

The global `--help`, `--version` and `--build-label` flags are answered before this command runs. The global `--root`, `--wide`, `--no-color` and `--no-banner` flags are accepted when the parser reaches this command. An option that belongs to another verb is refused.

**No refusal prints a value of the command line that can be a signed address** ([#2760](https://github.com/headwater-ai/headwater/issues/2760)). [`headwater taxonomy`](headwater-taxonomy.md) states the three cases of such a value. A refusal is what a verb writes to standard error. One rule covers each verb, each operand and each option value. Before a text goes to standard error, `[not shown]` replaces each such value in it. The rest of the text stays, and the exit status does not change. The rule also covers the two halves of `<left>=<right>`.

**No word of a refusal has eight or more consecutive letters and digits of the credential text of such a value.** This holds in each form in which a verb writes the value, such as the slug of `--title` in a path. The rule compares letters and digits in lower case, and it skips each other character. The credential text of a word is its user information and the text after its first `?` or `#`. White space parts the words of a value, but a line end does not, because an address can be wrapped. So `C# decisions` and `Is this done? The contract stays` have no credential text.

A shorter piece can stay in a message. The rule hides a part of four to seven bytes only where the message prints the part as typed. It also hides the part as a path, or with its control characters as text. A part of fewer than four bytes is also an ordinary word. An ordinary word that has eight letters of the credential text in a row is hidden too.

A refusal of a running verb names these values in full:

- A value that something is at, below the working directory or below `--root`. The engine reads this once, before the verb runs.
- A value that opens with `./`, `../`, `.\`, `..\`, `\` or one `/`. To have an absent path named, open it with `./`.
- A place in a document that is there, as in `docs/x.md#heading`. The text before the first `#` names a file or a directory that is there, and it holds no `?` and no `@`.

A value or a part of fewer than eight bytes, such as `#27`, is replaced only where no letter and no digit adjoins it. A value with no letter and no digit, such as a lone `?`, is never replaced.

Some refusals come before the verb runs ([#2735](https://github.com/headwater-ai/headwater/issues/2735)):

- An extra argument, an unknown option, and an option value that the parser refuses, such as the one of `--now`. An ordinary word is named, as in `check docs`.
- A first or second word that is not a verb.
- An absent `--root` that can be a signed address. The message is "`--root` takes the path of a repository. Nothing opens at this argument". These verbs do not refuse one, because they read no root: `hook`, `help`, `completions`, `releases`, `json` and `merge-driver`. None of them prints the root.

The parser, the refusal of an unknown word, `publish --package`, and the package and range of `releases` read no disk. So they hide each such value, also where something is at it. A value that opens with `./` is named there too.

The rule has two limits:

- It does not change standard output. A report there can print its input. Examples are the task of `route`, the paths of `check --path`, `sweep plan --under`, and the `--set` and `--exclude` of `probe plan`. `check --strict --path` can exit 1 with such a report.
- An address in a form that is also the form of an ordinary path is printed. [`headwater taxonomy`](headwater-taxonomy.md) lists these forms.

## Exit status

**0** when the selected command node exists and its help is printed. This includes the root screen.

**1** when a requested verb or second word does not exist, or when the command line has an invalid option or extra word. The refusal names the word, unless the word can be a signed address, and points to `headwater --help`. It renders in the error role when standard error is a terminal, and plainly otherwise, the rule every command follows.

Help output goes to standard output. A successful run writes nothing to standard error. A refusal writes its message to standard error and writes no help screen.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

`NO_COLOR`, set to any value, has the same effect as `--no-color`. `HEADWATER_NO_BANNER`, set to any value, has the same effect as `--no-banner`. `COLUMNS` affects the global width helper only when a caller uses the width option on a command that reads it. This command uses the parser's command tree and does not read the corpus.

## Files

None. The command reads no repository file and writes no file.

## See also

[`headwater --help`](https://github.com/headwater-ai/headwater/blob/main/engine/crates/cli/src/lib.rs) is the root command grammar.

[`headwater completions`](headwater-completions.md) writes shell completion scripts from the same command tree.

[`headwater check`](headwater-check.md) documents a command whose help output describes a corpus-reading verb.
