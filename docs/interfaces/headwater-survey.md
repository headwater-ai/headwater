---
id: HW-IFACE-headwater-survey
status: current
status_since: 2026-12-16
summary: "How one command reports the broken links and dead heading links of any git repository with no setup. It also reports each replacement that only one of two files records. It names the links it does not judge, and it never writes."
last_verified: 2026-12-31
title: "headwater survey"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/survey.rs
    - engine/crates/cli/src/survey/links.rs
    - engine/crates/cli/src/survey/records.rs
    - engine/crates/cli/src/survey/statements.rs
    - engine/crates/vcs/src/tracked.rs
  traces_to:
    - HW-DR-0132
---

# headwater survey

## Synopsis

    headwater survey [--exclude <glob>]... [--all] [--json] [--root <path>]

The command reads every Markdown file that git tracks in the repository that holds the root. It reports each link to a file that is not there and each link to a heading that is not there. It also reports each replacement that only one of the two files records. It needs no setup and writes nothing.

## Description

**What it reads.** The command asks git for the files of the index, with `git ls-files --stage`, from the top of the work tree that holds `--root`. So the list is the same on each machine and each operating system. It reads each tracked file that ends in `.md`, `.mdx` or `.markdown`. It never opens a symbolic link, and it never enters a submodule. It also refuses a file that a symbolic link in a parent directory reaches from outside the repository. It does not read a file that is not on disk. It also does not read a file larger than 8 MB, or a file that is not UTF-8 text. It names each of these files under `Not read`. It reads no lock, no overlay and no taxonomy. A repository whose setup is broken therefore gets the same report as a repository with no setup.

**Which links it reads.** It reads each link of the Markdown text. It does not read an image, the marker of a footnote, an email address, or a link with a scheme such as `https:`. It reads a link that stands inside a footnote. It also does not read a link in a block quote, in code or in an HTML comment. It does not read the `href` of an HTML `<a>` element. It reads the destination with the reader that `headwater check` uses, so the two commands read a destination the same way.

**The case table.** The command gives each link one verdict. It tries the rows in this order, and the first row that matches gives the verdict.

| Row | The destination | The verdict |
|---|---|---|
| 1 | is a tracked file or directory, as written or with its percent escapes decoded. It is read from the page, or from the top of the repository when it starts with `/` | fine |
| 2 | holds `://` and has no valid scheme | broken: not a usable address |
| 3 | holds `{`, `}`, `<`, `>`, `$`, `*` or `...` | not judged: a placeholder |
| 4 | starts with `@` or `~` | not judged: an alias |
| 5 | starts with `/` | not judged: an address on a built site |
| 6 | goes above the top of the repository, or through a symbolic link or a submodule | not judged: it leads out |
| 7 | does not start with `.`, and is a tracked path from a directory between the page and the top | not judged: an address on a built site |
| 8 | is a tracked path when `.md`, `.mdx`, `.markdown`, `/index.md`, `/index.mdx` or `/README.md` is added | not judged: a page of a built site |
| 9 | ends with `/`, has no extension, or ends with `.html`, `.htm`, `.php` or `.aspx` | not judged: a page of a built site |
| 10 | has an extension that is not Markdown and that no tracked file has | not judged: a build writes it |
| 11 | is ignored by git, or is on disk and not tracked | not judged: a build writes it |
| 12 | is a tracked path in a different case | broken, with the correct spelling |
| 13 | any other destination | broken: no file is there |

Row 7 does not try the top of the repository itself. So a link from `docs/adr/` to `CONTRIBUTING.md` is broken when that file is only at the top. The report gives the path to it.

**Heading links.** The command judges a heading link only when its target is a Markdown file that it read. A link to a directory goes to the `README.md` of the directory. The heading link is fine when the fragment is one of these:

- the slug that GitHub makes from the text of a heading, with the same numbers for a repeated heading, or that slug with the explicit marker or the HTML tags removed
- an explicit id: `{#id}`, `{#id .class}`, `{: #id }`, `{/* #id */}` or `<!-- #id -->`
- the value of an HTML or JSX `id=` or `name=` attribute, or the slug of a raw `<h1>` to `<h6>` element
- any of these with a `user-content-` prefix, `#top`, an empty fragment, or `#readme` on a README

A heading in a footnote is a heading here, so a link to it is fine. That is so even when no marker uses the footnote.

It does not judge a fragment that starts with `:~:text` or `/`, that holds `=`, or that is a line such as `#L10`. It does not judge a fragment that differs from an anchor only in case. It also does not judge a fragment that matches an anchor in its letters and digits alone. It does not judge a heading link to a page that pulls in another file (`@include`, `{% include`, `{{<`, `{{%`, `--8<--`, `{!`, or an import of Markdown), to a file whose name starts with `_`, or to an `.mdx` file with a component. Every other heading link is a dead heading link.

**Survey and check.** The two commands differ in one direction only. Where `headwater check` reports a link as broken, survey can say "not judged". Survey reports a link as broken only where `check` reports it too, on a page that `check` reads. The one exception is row 12 on a file system that ignores case.

**Templates and test files.** The command reads them, and it leaves their findings out of the default text with a count. A path is a template or a test file when the first or last word of its file name is `template`, or when one of its directories is named `template`, `templates`, `_templates`, `fixture`, `fixtures`, `__fixtures__`, `testdata`, `test-data`, `test`, `tests`, `__tests__`, `node_modules`, `vendor` or `third_party`, or ends with `-tests` or `-fixtures`. The comparison ignores case. A directory that ends with `-templates` is not on the list, because a project can document a feature in one.

**Decision records.** The command counts the files that look like decision records. A file is a record when its name is `ADR` and then digits, or when its name starts with 2 to 8 digits in a directory named `adr`, `adrs`, `decisions`, `decision-records`, `architecture-decisions`, `architecture-decision-record`, `architecture-decision-records`, `architectural-decisions` or `decision-log`. A record also says that another record replaced it when its first 40 lines hold the words "superseded by" anywhere in a line. A link or a number after those words must lead to one record.

**Replacements.** A file can say that it replaces another file, or that another file replaced it. The command reads both directions in every Markdown file that it reads, and not only in decision records. It leaves out templates and test files. These are the wordings and the front matter fields that it reads:

| What the file says | The wordings | The front matter fields |
|---|---|---|
| It replaces another file | `supersedes`, `replaces`, `obsoletes` | `supersedes`, `replaces`, `obsoletes` |
| Another file replaced it | `superseded by`, `replaced by`, `obsoleted by` | `superseded_by`, `replaced_by`, `obsoleted_by`, `succeeded_by`, and `status: superseded by <x>` with any of the three wordings |

A wording is a statement in the first 40 lines after the front matter, when these conditions are true:

- The line opens with the wording. A list mark, a heading mark, a table mark, emphasis and the word `Status` can come before it.
- The wording has no subject, or its subject is `It`, `This`, or `This` and a noun. The nouns are ADR, record, decision, document, page, design, proposal, RFC, spec and specification. These words can follow the subject: `is`, `was`, `has`, `been`, `now`, `also`, `already`, `since`, `in`, `part`, `partly`, `partially`, `fully`, `completely` and `entirely`. Any other word is a doubt, so "This page no longer replaces" is not a statement.
- A link to a tracked Markdown file follows the wording on the same line. Only a colon, `the`, `previous`, `earlier`, `older`, `old`, `original` or one of the nouns can come between them. A list of links counts when nothing follows the list.
- Between two decision records in one directory, a number can take the place of the link, such as `Supersedes ADR-0003`. No word can follow the number, and one record alone must have it.

A field is read at the top level or under `relations`, and it holds one value or a list. The letter case of a replacement field does not matter, but the command reads the keys `relations` and `status` in lower case only. A field of two words has an underscore, a hyphen or nothing between them, such as `succeeded_by`, `succeeded-by` and `succeededBy`. The words "succeeded by" are a statement only as a field, because a sentence with them can link the next item of a series. A value is a path from the file, a path from the top, or a link. If it is none of these, it is the `id` of exactly one file. If no file has that `id`, it is a number, as between two records. A value that leads to no file, or to two files, gives no line.

The report names a pair of files when only one of the two records the replacement:

- **The new file says it, and the old file is silent.** The old file is silent when its front matter and the 40 lines after it, read as raw text, hold none of `superseded`, `superceded`, `replaced`, `replacement`, `obsolete`, `deprecated`, `succeeded by`, `succeeded_by`, `succeeded-by` and `succeededBy`. The letter case does not matter, and a word counts inside a longer one, such as `supersededBy`. A comment and a field with no value count too. So a file that has an empty `superseded_by:` field, or that says "It replaced a form" or "It obsoletes a form", gives no line. The words `supersedes` and `replaces` do not count. So the command still names a file that says only what it replaced itself. A file that says it only in other words, such as `retired` or `no longer in force`, or only after those 40 lines, counts as silent. A link to the new file does not say that the old file was replaced.
- **The old file says it, and the new file does not mention the old file.** Between two records, a mention is the file name of the old record without its extension, its number or its `id`. Between other files, a mention is the file name without its extension, the first heading, the `title` or the `id`. The first heading is the first one that is not in a footnote. A statement that the new file replaces the old one is also a mention.

Every doubt gives no line. For the wordings in the table, the command does not read a statement in a block quote, in code or in an HTML comment. Each rule here on a quote, code, a comment, an indent, a sentence or a heading has one exception. It is the words "superseded by" in a decision record, because the command finds them anywhere in a line. It does not read a line that starts with two or more spaces, or with a tab. One space at the start of a line does not stop it. So a `Status` section in a footnote gives no line when each line below its heading starts that way. A line of a footnote that starts with no space, or with one, is read as any other line. A line directly below other text can continue a sentence. The command does not read such a line when its first character, after spaces, tabs and emphasis marks, is a lower case letter. A list item starts a sentence of its own, so this rule does not stop it. It also does not read a line when the last heading above it holds a link. The subject of such a line can be another file. For a line outside a footnote, a heading in a footnote does not count. For a line in a footnote, the last heading above it counts, in a footnote or not. The command does not read `replaces` where `with` or `'s` comes directly after the link. It does not read a wording and a link on two lines. It does not read a number in the prose of a file that is not a decision record, such as "completely replaces OTEP 0008".

**The text.** The first line counts only what is broken, such as `2 broken links, 1 dead heading link.` At most 10 findings follow, by path and line, and then a count of the rest. Each finding is the file and line, what is wrong, and the repair where the command has one. The command offers three repairs: the one tracked file with the same name, the correct spelling of a path, and the address without its parentheses. Then the report gives what it read, what it left out, the decision records, the other replacements, and the next step. Where the two files of a replacement are in one directory, the line gives only the name of the second one. The report prints at most 10 records that say they replace a silent record, and then a count of the rest. The same limit applies to the replacements between other files. `--all` prints them all. The last line is `Nothing was written to this repository.` The text names no rule, because the run does not fail. Each path and each destination shows each control character, and each character that reorders or breaks a line, as visible text. For example, a right-to-left override is `\u{202e}`, and [HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) lists the set. So a file name cannot send an escape sequence to a terminal or change the order of a line. No color changes a word, and nothing in the text changes with the clock, the host or the width of the terminal.

**A repository that uses Headwater.** When the repository has a `.headwater/` directory, the report ends with `This repository already uses Headwater. For its full report, run: headwater check` in place of the next step. The command does not read the lock or the overlay there, and it does not obey a suppression comment.

**The JSON.** `--json` writes one object on standard output. Its members are `survey`, `root`, `files`, `links`, `findings`, `not_judged`, `records`, `replacements`, `excluded` and `uses_headwater`, in that order. Each finding has `rule`, `path`, `line`, `column`, `destination`, `problem`, `repair` and `left_out`. `rule` is the rule of `headwater check` that reports the same link. `problem` is `missing_file`, `wrong_case`, `bad_address` or `dead_heading`. `replacements` holds every pair of files where only one records the replacement, records included. Each pair has `old` and `new`, which are paths from the top of the repository. It also has `said_by`, which is `old` or `new` and names the file that records it. A finding in a template or a test file has `left_out` set to `true`. The JSON has no limit, and each value is exact, with the string escapes of JSON. A control character and a character that reorders or breaks a line are each written as such an escape.

**Limits.** The command judges the repository as git holds it, and not the site that a build makes from it. A page that a build script copies into the site gives a finding that is true of the repository and false of the site. On cosmos-sdk, 21 of 74 findings were of that type. The command does not read the link style that a site declares.

## Preconditions

`--root` must be inside a git work tree, and `git` must run.

## Options

| Option | What it does |
|---|---|
| `--exclude <glob>` | Does not read the Markdown files that the pattern matches, from the top of the repository. Give it once for each pattern. A file that is not read still counts as the target of a link. The text says how many files the option excluded. |
| `--all` | Prints every finding and every replacement with no limit, the findings in templates and test files, and each link that the command does not judge, with the reason. |
| `--json` | Writes one JSON object on standard output in place of the text. |
| `--root <path>` | Selects the repository. The command reads the whole work tree that holds the path. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that the command ran. A finding does not change the exit status, which is the same as `headwater check` without `--strict`. The command has no `--strict`, because `headwater check` is the gate.

**1** means that the root is in no git repository, that `git` did not run, or that git refused to read the repository. One sentence on standard error gives the reason, and standard output is empty, also with `--json`.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads no environment variable itself. The `git` that it runs reads its own, such as `GIT_DIR` and `GIT_CEILING_DIRECTORIES`.

## Files

| Path | How this verb treats it |
|---|---|
| The index of the repository | Read with `git ls-files --stage` for the tracked files and their modes. |
| Each tracked Markdown file | Read, and never written. |
| `.gitignore` and the other ignore files | Read by `git check-ignore`, for row 11. |
| `.headwater/` | Tested for its presence only. No file under it is read. |

## See also

[`headwater check`](headwater-check.md) reads the links of the documents in a corpus, and it is the gate. [`headwater init`](headwater-init.md) starts a corpus. [Bring an existing docs tree under Headwater](../how-to/bring-an-existing-docs-tree-under-headwater.md) starts with this command.
