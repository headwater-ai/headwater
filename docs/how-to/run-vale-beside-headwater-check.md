---
id: HW-HOW-run-vale-beside-headwater-check
status: current
status_since: 2026-12-23
summary: "Vale runs beside headwater check as a separate advisory step with one rule, a passive verb whose sentence names the agent. Nothing in Headwater reads its output."
last_verified: 2026-12-23
title: "Run Vale beside headwater check"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0041
---

# Run Vale beside headwater check

**Audience:** an adopter of Headwater, in a repository of their own. The consumer surface in `.headwater/overlay.yml` lists this guide, and `headwater check` holds it to that list.

## Before you start

This guide is optional. Nothing in Headwater reads the output of Vale, and a corpus that does not run Vale loses no verdict of `headwater check`.

[Vale](https://vale.sh/) is a prose linter that a different project publishes. [HW-DR-0041](../decisions/0041-q41-whether-vale-becomes-a-declared-regime-backend.md) rules that Vale stays a separate step, and that no taxonomy binds it. You run it beside `headwater check`, and you read its output separately.

You need these things:

- A corpus that `headwater check` already reads.
- A Linux x86_64 host with `curl`, `tar` and `sha256sum`. Each command of this guide ran on that platform and on no other. Vale publishes an archive for other platforms, and this guide does not show their digests.
- No Vale on the host. The guide installs one pinned version into a directory under your home directory.

The surface of Headwater does not list `vale` and `sha256sum` as programs of an adopter. The two shell blocks below run them on purpose, and each block says so in its source.

## What Vale adds, and what it must not repeat

The table shows each prose rule that `headwater check` has. Do not write a Vale rule for a row that the engine holds. Two tools that report one defect give you two lists to keep the same. The last row is the one row that the two tools share. The engine holds it only for a document whose kind binds a voice regime that forbids `agent_passive`. So the rule of this guide is for the files that the engine does not read in that way: a file of no kind, and a kind with no such regime.

The rows are not all on in each corpus. The `voice.forbidden_construction` row runs on a kind that names a voice regime, for example the `decision` kind of the standard package. Each `language` row runs only on a kind that binds a language regime. The rows do not all need the same thing from that regime. The four `language.controlled.not_met` rows need a `controlled` value that is not `none`. The `retired_terms` row needs only a regime that has a `retired_terms` list. The `source_form` row needs only a regime that sets `source_form`. The standard package binds such a regime from version 6.0.0, on every kind under `governed_document`. So a corpus on that package with an empty overlay gets the first five rows, and not the `source_form` row. On a version before 6.0.0, it gets no finding from the six. The paragraphs after the table show how to declare a regime of your own.

| What the tool reads | The rule of `headwater check` | Vale |
|---|---|---|
| A sentence that has more words than the limit of the language regime | `language.controlled.not_met`, a warning | No counterpart |
| A semicolon in a sentence | `language.controlled.not_met`, a warning | No counterpart |
| A contraction | `language.controlled.not_met`, an error | No counterpart |
| A British spelling. The engine has a table of 24 words that it reads under the tag `en-US`. The `spellings` list of the language regime adds words to it | `language.controlled.not_met`, an error | No counterpart |
| A term that `retired_terms` of the language regime lists | `language.retired_term.used`, an error when the entry names a replacement and a warning when it names none | No counterpart |
| A paragraph that has a line break in its source, where the regime sets `source_form` | `language.source_form.not_met`, an error | No counterpart |
| Three of the four categories that a voice regime can forbid: `future_intent`, `change_narration` and `phased_rollout` | `voice.forbidden_construction`, a warning | No counterpart |
| A passive verb in a sentence that names who does the action | `voice.forbidden_construction`, a warning, on each kind whose voice regime forbids the fourth category, `agent_passive`. The `declarative` regime of `headwater/standard` forbids it from version 5.13.0 | `Headwater.PassiveAgent`, the one rule of this guide |

To hold a kind to rules of your own, declare a language regime in your overlay. That regime then replaces the default of the package for that kind. Then bind it to each kind whose prose you want the engine to read. Put these keys in the `add` block of `.headwater/overlay.yml`. If your overlay is a block of `.headwater/taxonomy.yml`, write them there, four spaces further in ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). `house` is a name that you choose, and `decision` is one kind of the standard package.

```yaml
add:
  regimes.language.house:
    tag: en-US
    controlled: ASD-STE100
    profile: house
    source_form: one_line_per_block
    retired_terms:
      - term: seamless
        reason: "it stands in for what the joins would otherwise cost"
  kinds.decision.language: house
```

Then run `headwater taxonomy resolve`, because `headwater check` reads the lock and not the overlay. The next run of `headwater check` reports each finding of these rules in the documents of that kind that you already have. [Language is declared, not assumed](../spec/taxonomy-model.md#language-is-declared-not-assumed) states each member of a regime. To turn off one of the first four rows and keep the others, add an `exempt` line to the regime, such as `exempt: [semicolon]`. The other names are `sentence_length`, `contraction` and `spelling`.

A word list belongs in `retired_terms` of that regime, and never in a Vale rule. The engine reads `retired_terms` from your lock, so each finding has a rule, a severity and a place in the reports of `headwater check`. A word list in a Vale rule has none of these. When you need a term that the package does not list, add it to the regime that the kind answers to. Do not move the word list to Vale.

The standard package has a list to start from, on its `default` regime. It holds 11 filler words, such as "simply", and 28 wordy phrases, such as "prior to". From version 6.0.0, that regime reads each kind that names no other one, so the list is on. The block above replaces it for your decisions. On a version before 6.0.0, write `kinds.decision.language: default` in place of the block, and the list reads your decisions. [The word-list record](../decisions/0196-the-standard-package-ships-two-lists-of-retired-terms-on-a-regime-that-no-kind-binds-and-only-a-total-substitution-is-an-error.md) says which entries are errors.

A word list does not make you take the other rows. When you want the word list alone, write `controlled: none` in the block and remove the `source_form` line. The regime then reports a retired term and nothing else. To turn off every style check of the package, write `remove: [kinds.governed_document.language]` at the top level of your overlay ([the taxonomy model](../spec/taxonomy-model.md#language-is-declared-not-assumed)).

The one rule of this guide finds a sentence such as "The file is read by the engine." The sentence names the engine, so the remedy is a rewrite: "The engine reads the file." The rule does not report a passive verb whose sentence names no agent.

The rule is a pattern, and it does not find each passive that names an agent. It reads the word after "by". It reports when that word is an article or one of a short list of determiners. It also reports when that word starts with a capital letter. So it reports "sent by the server", and it does not report "sent by our server" or "rejected by alice". It does not report an agent that is a code span, because the configuration tells Vale not to read code spans. It reads the text of a link as it reads other words. So it reports a link only when the text of the link starts in one of those ways. It also leaves out a list of participles that are frequently not passive verbs, such as "sorted" and "followed".

The engine reads the same shape, and it differs from the rule in these ways. It reads only a document whose kind binds a voice regime that forbids `agent_passive`, where Vale reads each file that you give it. It reports each sentence one time. It reads no quotation, and it gives an agent that is a link the same test as other words. It also reads the `summary` in the front matter, which the configuration of this guide tells Vale not to read. Its list of irregular participles is shorter than the list of the rule, so the rule reports "was sold by the vendor" and the engine does not. An engine before the one that knows the category reports nothing for it.

## Steps

1. Download one release archive of Vale, and compare it with its SHA-256 digest. The digest below is the one that the checksums file of release 3.33.1 gives for this archive.

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=HW-DR-0041 keeps Vale a separate step that an adopter runs, and the owner ruled this guide on #2634 without adding vale or sha256sum to the consumer surface -->

```sh
mkdir -p "$HOME/.cache/vale-3.33.1"
curl -fsSL -o "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" https://github.com/vale-cli/vale/releases/download/v3.33.1/vale_3.33.1_Linux_64-bit.tar.gz
printf '%s  %s\n' 72ea3b5b3fd73a06c036e30327feba0d0f90b76bb0921164be389f3feeea6bf1 "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" | sha256sum -c - && tar -xzf "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" -C "$HOME/.cache/vale-3.33.1" vale
PATH="$HOME/.cache/vale-3.33.1:$PATH" vale --version
```

The third command prints the path of the archive and `OK`, and then it extracts the binary. The last command puts the directory first on `PATH` for that one command, and it prints `vale version 3.33.1`. When the third command prints `FAILED`, it extracts nothing. Stop there, and do not run a binary from that archive. When you change the version, change the digest in the same edit, here and in the workflow step of step 5.

2. Make the directory `.vale/styles/Headwater` at the root of your repository. In it, make the file `PassiveAgent.yml` with the content below. Copy the block as it is, because the last line is one long pattern.

```yaml
# Headwater.PassiveAgent
# The idea and the list of irregular participles come from write-good 1.0.8
# (https://github.com/btford/write-good, MIT, copyright (c) 2014 Brian Ford),
# as packaged for Vale at https://github.com/vale-cli/write-good. The rule is
# rewritten here. Keep this header with the file.
extends: existence
message: "'%s': the sentence names who acts, so make that the subject and write the verb in the active voice."
level: warning
ignorecase: true
nonword: true
scope: [paragraph, list, blockquote]
tokens:
  - '\b(?:am|are|were|is|was)\s+(?:\w+ly\s+)?(?:(?!(?:indeed|need|speed|seed|feed|embed|proceed|succeed|exceed|followed|identified|preceded|replaced|satisfied|grouped|sorted|ordered|compared|separated|delimited|joined|divided|multiplied|indexed|keyed|accompanied|un\w+)\b)\w+ed|awoken|been|born|beat|become|begun|bent|beset|bet|bid|bidden|bound|bitten|bled|blown|broken|bred|brought|broadcast|built|burnt|burst|bought|cast|caught|chosen|clung|come|cost|crept|cut|dealt|dug|dived|done|drawn|dreamt|driven|drunk|eaten|fallen|fed|felt|fought|found|fit|fled|flung|flown|forbidden|forgotten|foregone|forgiven|forsaken|frozen|gotten|given|gone|ground|grown|hung|heard|hidden|hit|held|hurt|kept|knelt|knit|known|laid|led|leapt|learnt|left|lent|let|lain|lighted|lost|made|meant|met|misspelt|mistaken|mown|overcome|overdone|overtaken|overthrown|paid|pled|proven|put|quit|read|rid|ridden|rung|risen|run|sawn|said|seen|sought|sold|sent|set|sewn|shaken|shaven|shorn|shed|shone|shod|shot|shown|shrunk|shut|sung|sunk|sat|slept|slain|slid|slung|slit|smitten|sown|spoken|sped|spent|spilt|spun|spit|split|spread|sprung|stood|stolen|stuck|stung|stunk|stridden|struck|strung|striven|sworn|swept|swollen|swum|swung|taken|taught|torn|told|thought|thrived|thrown|thrust|trodden|understood|upheld|upset|woken|worn|woven|wed|wept|wound|won|withheld|withstood|wrung|written)(?=\s+by\s+(?:(?:the|a|an|this|that|these|those|each|every|no|any|all|their|your|you|nobody|nothing|somebody|someone)\b|(?-i:[A-Z])|[#`\[]))'
```

Keep the five comment lines at the top of the file. They give the source of the idea and of the participle list, its license and its copyright line. The style is a file in your repository, so Vale downloads no style package.

3. Make the file `.vale.ini` at the root of your repository with the content below.

```ini
# Vale runs beside headwater check, and nothing in Headwater reads this file.
# A word list is a retired_terms entry of the overlay, and never a rule here.
StylesPath = .vale/styles
MinAlertLevel = suggestion
# code and tt are code spans. text.frontmatter is each front matter field.
# The taxonomy governs front matter. A rule with no scope line reads a
# summary as prose when this line does not name that scope.
IgnoredScopes = code, tt, text.frontmatter

[*.md]
# This section has no BasedOnStyles line, so a rule runs only when a line
# here names it.
Headwater.PassiveAgent = YES
```

Do not add a `BasedOnStyles` line. That line turns on each rule of a style, and a later rule in the directory then runs with no decision from you.

The rule of this guide reads paragraphs, list items and block quotes only, so it does not read front matter. Keep `text.frontmatter` in `IgnoredScopes`. A rule that has no `scope` line reads each front matter field as prose when the line does not name that scope.

4. Run Vale from the root of your repository. `docs` is the directory of your documents. Give your own directory when it has a different name.

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=HW-DR-0041 keeps Vale a separate step that an adopter runs, and the owner ruled this guide on #2634 without adding vale to the consumer surface -->

```sh
PATH="$HOME/.cache/vale-3.33.1:$PATH" vale --output=line --glob='!{docs/reviews/**,docs/fixtures/**}' docs
```

Each line of the output is one alert: the path, the line, the column, the rule, and the message. The message quotes the passive verb that it found. No output means no alert. The `--glob` option names the trees that Vale does not read, and the two patterns here are examples. Put in it each tree that holds text you did not write as prose of your own, such as review records and fixtures. A pattern that matches no file changes nothing.

The command exits with status 0 when it prints alerts. Vale exits with status 1 for an alert at the `error` level, and the rule is at the `warning` level.

5. Add one step to the job of your workflow that runs `headwater check`, after that step.

```yaml
      - name: Vale beside headwater check (advisory)
        continue-on-error: true
        timeout-minutes: 2
        run: |
          mkdir -p "$HOME/.cache/vale-3.33.1"
          curl -fsSL -o "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" https://github.com/vale-cli/vale/releases/download/v3.33.1/vale_3.33.1_Linux_64-bit.tar.gz
          printf '%s  %s\n' 72ea3b5b3fd73a06c036e30327feba0d0f90b76bb0921164be389f3feeea6bf1 "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" | sha256sum -c - && tar -xzf "$HOME/.cache/vale-3.33.1/vale_3.33.1_Linux_64-bit.tar.gz" -C "$HOME/.cache/vale-3.33.1" vale
          PATH="$HOME/.cache/vale-3.33.1:$PATH" vale --output=line --glob='!{docs/reviews/**,docs/fixtures/**}' docs
```

The step is advisory for two reasons. The level of the rule is `warning`, so an alert does not fail the step. `continue-on-error` keeps the job green when the download fails. Keep the step advisory. The remedy of the rule is a rewrite, and Headwater does not block on a finding whose remedy is a rewrite.

## Mark a deliberate exception

Put one Vale comment before the text and one after it. Vale reports no alert of the rule between the two comments.

```markdown
<!-- vale Headwater.PassiveAgent = NO -->

The lock is written by the resolver.

<!-- vale Headwater.PassiveAgent = YES -->
```

The two tools read different directives. A `headwater allow=` directive does not silence Vale. A Vale comment does not silence `headwater check`.

## What this guide does not do

No finding of Vale appears in the output of `headwater check`, in its JSON, in its SARIF or in the register. No obligation counts one. [HW-DR-0041](../decisions/0041-q41-whether-vale-becomes-a-declared-regime-backend.md) gives the reasons.

Vale reads the Markdown source and not the documents that the engine parses. It reads a sentence in a block quote as a sentence of your own. It does not read a fenced code block, a code span or front matter under this configuration.

## How to know it worked

Add this sentence to one document of your corpus: "The file is read by the engine." Run the command of step 4 again. The output has one new line that names the document, the rule `Headwater.PassiveAgent` and the words `is read`.

Change the sentence to "The engine reads the file." Run the command again, and the line is gone.

Run `headwater check` before and after step 5. Its findings are the same, because it does not read Vale and Vale does not read it.
