---
name: headwater-sweep
description: Run a coherence sweep over a slice of this repository's corpus — read the documents and report contradictions, quiet supersessions, undefined concepts, audience mismatches and unwritten sections that no check can see. Use when asked to sweep the corpus, audit it for coherence, look for documents that disagree, or find out what the linter cannot. It reaches a model, which is you, and its output is a proposal a person accepts rather than a verdict anything gates on.
---

# Headwater coherence sweep

A sweep is the mechanism for what no rule reads. The check layer decides cohesion: links that land, facets that hold, identifiers that bind. Coherence is whether the corpus adds up to one account, and structural checks cannot discharge it.

**You are the middle part of the mechanism, and there is no other.** The engine writes a briefing, you read the documents, and the engine reads your file back. Nothing in the engine reaches a model. If you do not read the documents, nothing does.

**Nothing gates on your output, and that is deliberate.** `headwater sweep report` exits 0 whatever it finds, and a run of it can never fail a build. Your output is a proposal that a person reads and accepts. So do not soften a finding to be safe, and do not pad the list to look productive. A finding nobody can adjudicate in seconds is noise, and noise is what makes a team turn the whole sweep off.

## Run the engine

`headwater` may not be on PATH. Run `command -v headwater`, and if it prints nothing, run `ls */target/*/headwater` to find this repository's own build. Call the engine by the path that prints in every `headwater` command of this skill. Never fall back to grep because the bare name failed.

## The three steps

### 1. Ask for the briefing

    headwater sweep plan --under <dir>

`--under` is the slice, as a path prefix under the corpus root. This briefing has no sampling rule, and the engine will not pick a slice for you: name the corner of the corpus that is worth the reading. Without the flag the slice is the whole corpus, which is usually more than one sweep should claim. The second slice below, `--governs`, is the one that samples, and a seed it prints fixes the sample.

The briefing gives you every classified document in the slice with its identifier, kind, title and summary, plus **every edge the graph already declares between two members**. It also states the extent: how many documents are in the slice against how many are in the corpus.

### 2. Read the documents

Open them. All of them. The briefing carries pointers and no prose, because a sweep whose agent never opened a file cannot cite a passage, and a citation is the only part of your work the engine can confirm.

Report only these five classes:

- **undeclared_conflict** — two documents contradict each other, both are current, and neither says so. A conflict that is already declared is a deterministic check, so the value is entirely in the ones nobody noticed.
- **quiet_supersession** — a newer document has overtaken an older claim, and the older one still reads as live.
- **undefined_concept** — a term is used across the slice and defined in none of it.
- **audience_mismatch** — the audience the document declares could not act on what it says.
- **unwritten_section** — a heading the kind requires, over prose that says nothing about it. A record whose sections each read the scaffolder's own prompt passes every check, and this class is how a sweep finds it.

**Readability is not one of them, and no sixth class is coming.** Every class above names two things that do not fit, and a finding about prose being hard to read names one. With no second term the quotation is the finding rather than evidence for it, so the intake would confirm what `grep` confirms. That work is a hand pass over the prose.

**A source file is not a slice member either.** `--under src` names nothing, because the census types documents, and `intake` refuses a path that is not a typed row of it. That refusal is what catches a model inventing a path, and over a tree where any file may be a member it weakens to "the file exists".

**A stated practice that no path backs is a hand pass beside the sweep, and it is not a sixth class.** The shape is a document that says a named path holds a practice, and a tree that holds nothing at that path. "Specs live in" a directory, "the source of truth for" a subject, and a literal command such as an `ls` of a directory are the usual forms. It cannot be a class, because its second term is a path in the tree and not a typed document, and `intake` refuses a path that is not a census row. It is a hand pass and not a check rule, because to tell an absent directory from one that nobody meant to exist is a judgment. Run it in three steps. First, collect every path that the governing prose names. From the repository root, this command prints each backticked path whose first segment the tree tracks and whose whole path the tree does not track, with its file and line:

    git ls-files '*.md' | while read -r f; do
      grep -no '`[.a-zA-Z_][a-zA-Z0-9_.-]*/[a-zA-Z0-9_./-]*`' "$f" | while IFS=: read -r n p; do
        p=${p#?}; p=${p%?}
        case "$p" in ./*|*..*) continue;; esac
        [ -n "$(git ls-files -- "${p%%/*}" | head -n 1)" ] || continue
        [ -n "$(git ls-files -- "$p" | head -n 1)" ] || printf '%s:%s\t%s\n' "$f" "$n" "$p"
      done
    done

Second, read the line of every path it prints, and not a sample. Third, judge each one: a claim about this tree, an example, a path in another repository, a retired tool that the text says is retired, or a file that a build or a run writes. Only the first is a finding. The command misses a path with no slash, a path outside backticks, and a code span that holds a space, such as a whole command. So read the lines around each claim that it finds for the same path in those forms. A finding goes wherever this repository records an open gap. It never goes to `sweep report`.

Two rules bound what you may report.

**Never report an edge the briefing already lists.** A finding that restates the graph is a defect in the sweep rather than a fact about the corpus. The intake refuses one whether or not you read the briefing, so this rule costs you a finding rather than catching one.

**Quote, and never paraphrase.** The engine searches the document for every quotation you attribute to it, with runs of whitespace collapsed and nothing else relaxed. A near-miss is refused and never reaches the person who asked for the sweep. Copy the passage.

### 3. Write the file, then hand it back

Write YAML in the shape the briefing prints, then run:

    headwater sweep report <path>

The report tells you what was carried and what was refused, and it names the test each refusal failed. Read it. A refusal is about your work rather than about the corpus, and the four it can report are a quotation the document does not hold, a path that is not a classified document, a class outside the five, and a proposal the graph already declares.

## A second slice: read a document against the code it governs

A check holds that a document points at the right file. It cannot hold that the text says what the file does. That is a reading, and you run it in your own session, at your own cost. Headwater calls no model and holds no key.

    headwater sweep plan --governs [--sample <n>] [--seed <text>] [--under <dir>]

The briefing lists pairs. A pair is a `governs` edge from a classified document to a file or a pattern of files, so a source file is still never a member: it reaches you only as the target of an edge the graph declares. The suspect pairs come first, because their recorded `verified_revision` is not the revision of the file now. A sample of the rest follows, up to `--sample` pairs in total, 20 by default. The order of the sample is a digest of the seed, so one seed over one tree lists the same pairs. The briefing prints the seed, and you pass it back with `--seed` to repeat a reading.

Read at the depth the briefing names, `every_claim`: every sentence of the document that states what the governed file does. Then write one reading for each pair, in the `readings:` shape the briefing prints. Copy the two revisions as they are listed, give one of `agrees`, `disagrees` and `cannot_tell`, and copy the sentence from the document. Copy a short excerpt of the file into `code` where it shows your verdict. For each `disagrees`, name in `owner` the person or the team that answers for it. Ask the person you work for if you do not know.

    headwater sweep report <path>

The report confirms each reading or refuses it with the reason. It refuses a pair the graph does not declare, a revision that is not the revision of the tree now, a sentence or an excerpt it cannot find, a verdict outside the three, and a `disagrees` with no owner. A revision that moved means that the document or the file changed after the briefing, so plan again and read again. The report counts the confirmed readings by verdict. For each confirmed `disagrees` it prints one proposed obligation record with its owner, and for the confirmed readings together it prints one proposed evidence record. Each is a `headwater new` command and the text to paste. It writes nothing, and it never stamps a `verified_revision`. Hand both records to a person, who runs the commands and commits the result.

## The best outcome is an edge, and you do not write it

The best outcome of a sweep is not a finding but a declared `conflicts_with`. After the edge is declared the engine owns the problem permanently and no sweep needs to find it again. So propose one whenever the class implies one, in the `proposal` block of a finding.

Propose it and stop there. `headwater sweep report` prints the front matter that would declare the edge and it writes nothing, and there is no flag that makes it write. Do not apply the proposal yourself either. An agent that accepts its own work at the scale of a corpus is the failure this rule prevents, and a proposal you apply to yourself is that same act.

## What the engine confirms, and what stays yours

It confirms the citation and the novelty. Every quotation is really in the document you named, every path is really a classified document, and the graph does not already carry the edge you proposed.

It confirms nothing about whether you opened the slice. The extent the report states is the slice that was asked for, not the set you read, and nothing can tell the two apart. That is on you.

It confirms nothing about whether you are right. Whether two passages contradict each other is your reading, the report says so on the line that carries it, and a second sweep may not return the same set at all. That is why absence means nothing here: a slice you did not sweep and a slice with no problem produce the same silence.
<!-- installed by headwater init --harness, digest sha256:af0e86072ad8e05b26cef2ecaad276d4fcc25efbee73f2995c6a7e39ad6a467e -->
