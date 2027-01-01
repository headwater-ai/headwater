---
id: HW-IFACE-headwater-sweep
status: current
status_since: 2026-09-06
summary: "Why no result of headwater sweep can move an exit status, and the four caller errors that move one anyway."
last_verified: 2026-08-24
title: "headwater sweep"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0024
    - HW-DR-0076
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/sweep/src/lib.rs
    - engine/crates/sweep/src/governs.rs
    - engine/crates/sweep/src/intake.rs
    - engine/crates/sweep/src/record.rs
    - engine/crates/cli/tests/sweep.rs
---

# headwater sweep

## Synopsis

    headwater sweep plan   [--under <path>] [--root <path>]
    headwater sweep plan   --governs [--sample <n>] [--seed <text>] [--under <path>] [--root <path>]
    headwater sweep report <path> [--format text|json | --json] [--root <path>]

`plan` takes no operand. `--sample` and `--seed` belong to `--governs`, and the parse refuses either one without it. `report` takes exactly one, which is the path of the file an agent wrote back. Four inputs are refused. A bare `sweep`. A `sweep report` with no path. A second word that is neither `plan` nor `report`. A `report` with more than one path, which the message calls a verb the binary does not carry.

## Description

The coherence sweep is a sampler and never a check. It reports the five classes below, and no rule of the check layer reads any of them.

- `undeclared_conflict`: two documents contradict each other, both are current, and neither says so
- `quiet_supersession`: a newer document has quietly overtaken an older claim
- `undefined_concept`: a term is used across the slice and defined in none of it
- `audience_mismatch`: the audience the document declares could not act on what it says
- `unwritten_section`: a heading the kind requires, over prose that says nothing about it

**The verb is two halves with a model between them, and no code here performs the middle part.** `plan` writes the briefing an agent reads. A person or an agent then reads the documents and writes one file. `report` reads that file and states what this engine could confirm about it.

**`plan` is deterministic and states its own extent.** Two runs over one tree write the same bytes. Without `--governs`, there is no sampling rule, because a slice this engine picked would be an unreproducible sample dressed as a reproducible one. The caller picks the slice with `--under`. The briefing names six things.

- the slice, as the prefix a caller passed
- the count of documents in the slice, against the count in the corpus
- the digest of the lock the plan was taken under
- what the graph already declares between two members of the slice
- the shape of the file to write back, as a YAML skeleton
- the five classes, each with the sentence that defines it

**`plan --governs` lists pairs of a document and the code it governs, so that a reader can compare the text with the code.** A pair is one edge of a relation in the `governance` family, from a classified document under `--under` to an anchor. No other edge is a pair. So a code file reaches the briefing only as the target of an edge that the graph already declares. The member of the slice stays the classified document, which is what [HW-DR-0024](../decisions/0024-q24-readability-and-what-a-sweep-can-be-asked-about.md) rules: a source file is not a slice member. A pair is a stricter test than membership, because the document and the target must also be the two ends of one declared edge. The reopening condition of that ruling, a census that types something other than a document, is not met here.

**The suspect pairs come first, and the seeded sample comes after them.** A pair is suspect when `Edge::suspect_revisions` says so: the edge records a `verified_revision`, and the anchor now has a different revision. That is the one comparison that `relation.target.suspect` and `headwater route` read. All the suspect pairs are listed, in the order of the document path and then the target. The other pairs follow in a seeded order, until the briefing lists `--sample` pairs in total. A suspect pair is never dropped to make room. When the suspect pairs alone are more than `--sample`, the briefing lists all of them and no sampled pair, and it says so.

**The sample is a function of a seed, so it is reproducible.** The order of a pair that is not suspect is the order of `sha256(seed + "\n" + document path + "\n" + normalized target)`. The seed is the digest of the lock, unless `--seed` gives another text. The briefing prints the seed, and so does the skeleton of the file to write back. One seed over one tree writes the same bytes each time. A different seed gives a different sample.

**The `--governs` briefing names seven things, and it states its extent in each part.**

- the slice, the seed and the digest of the lock
- the count of suspect pairs listed, against all suspect pairs in the slice
- the count of sampled pairs listed, against all pairs in the slice that are not suspect
- each pair, with the six fields below
- the depth of the reading, as a name and the instruction that the name stands for
- the shape of the file to write back, as a YAML skeleton with a `readings:` sequence
- the three verdicts, each with the sentence that defines it

**A pair has six fields.** The first is the document path and its identifier. The second is the governed target. The third is the body digest of the document, which `relation.source.body_changed` compares. The fourth is the current revision of the anchor. The fifth is the recorded `verified_revision`, where the edge has one. The sixth says whether the pair is suspect or sampled.

**The briefing names a target as a reader types it.** That is the normalized target of the edge. An anchor over more than one pattern is named by its patterns, joined by `, `, and not by the encoded identity of the anchor.

**The depth is `every_claim`, and it is the only depth.** The instruction is: "Read every sentence of the document that states what the governed file does, and give one verdict for each pair." The skeleton repeats the name. A second depth is a later change, and counts made at two depths do not compare.

**A reading has eight fields.** `document`, `target`, `document_revision` and `target_revision` copy the pair. `verdict` is one of `agrees`, `disagrees` and `cannot_tell`. `sentence` is a sentence copied from the document. `code` is optional, and it is an excerpt copied from the target. `owner` names the person or the team that answers for a disagreement. A reading that disagrees must name one, and the other two verdicts may. `report` reads the sequence back, and the paragraph after the next one states what it confirms. The skeleton writes the seed and the slice as YAML scalars that read back as the same text. A seed with a line break or a colon is written in double quotes.

**`report` confirms and never believes.** Every quotation is located in the document it names, and a finding whose quotation is not there is refused. A paraphrase is not a quotation. Five more findings are refused. One names a path that is not a classified document. One names a class outside the five. One proposes an edge the graph already carries, and a relation that is its own inverse carries that edge both ways round. One proposes an edge between two kinds that the relation does not admit at the ends the finding names. One proposes an edge from a document to itself. A file whose `taxonomy:` digest is not the digest of the lock is refused whole. A sweep planned against one taxonomy and read back against another compares two corpora.

**`report` reads a `readings:` sequence beside `findings:`, and a file can carry one of the two or both.** A file that carries neither is refused whole. `report` confirms five things about each reading, and it refuses a reading that fails one of them with the reason. It never refuses the whole file for one bad reading.

- The `document` and the `target` are the two ends of one edge that the graph declares, in the `governance` family, to an anchor. The `target` is written as the briefing lists it. This is the test of [HW-DR-0024](../decisions/0024-q24-readability-and-what-a-sweep-can-be-asked-about.md) again: no source file becomes a member.
- The `document_revision` is the body digest of the document on this tree.
- The `target_revision` is the revision of the anchor on this tree, or `none` where the anchor has no revision, as the briefing prints it. When the document or the target changed after the briefing, the reading is of another revision. `report` names the end that moved.
- The `sentence` is in the document, located as a quotation is located. A `code` excerpt, when there is one, is in a file that the target matches and in no other file. Where the target names a region, the excerpt is in that region.
- The `verdict` is one of the three values. An `owner`, when there is one, is one line of text that is not blank, and a reading that disagrees has one. A sequence, a mapping, a blank value and a value with a line break are each refused.

**The report prints each confirmed reading with the edge, both revisions, the verdict, and the sentence with its line.** It counts the readings by verdict, and it states the denominator: the readings confirmed out of the readings that the file holds. The text report prints a readings part only for a file that carries `readings:`, so the report of a file of findings is unchanged. `report --format json` carries a `readings` member, which is `null` for a file that carries no `readings:` key. A confirmed reading is a proposal, as a finding is. It discharges no obligation, and `report` writes no `verified_revision`, because that would be an agent that stamps its own reading ([HW-OBL-0108](../obligations/0108-an-agent-writes-the-acceptance-stamp-of-every-document-in-this-corpus.md)). The return file stays out of the corpus, as [HW-DR-0076](../decisions/0076-a-probe-budget-prices-a-run-identity-fixed-before-the-run-and-a-committed-transcript-and-a-sweep-has-neither.md) rules: no budget prices the reading, and nothing retains the file.

**Each confirmed reading that disagrees proposes one obligation record, with its owner.** A reading that agrees, a reading that cannot tell and a refused reading propose none. The record is of the kind that serves the purpose `obligation` in the lock. The report finds that kind by its purpose and never by its name. Where more than one kind with an identifier scheme serves the purpose, the report takes the first by name, and it names the others. The report prints the `headwater new` command that writes the record, with a title and a summary. It adds a `--facet` option for each required facet that has a closed set of values and no role, with the values to choose from. Then it prints the `owner:` line for the front matter, when the taxonomy declares an `owner` facet. Last, it prints the text of the `Context` and `Obligation` sections. The text names the edge, both revisions, the sentence with its line, the excerpt when there is one, and the owner. Where the lock declares no kind for the purpose, the report says so on one line.

**The confirmed readings of one file propose one evidence record.** It is of the kind that serves the purpose `evidence`, found as the obligation kind is found. The report prints the `headwater new` command and a `Readings` section. The section lists every confirmed reading with the edge, both revisions, the verdict and the sentence. It lists no refused reading. This is the record that the accuracy audit of [the assurance model](../spec/assurance-model.md) describes, an evidence record with its own kind. The return file stays out of the corpus, as HW-DR-0076 rules. A file with no confirmed reading proposes no evidence record.

**`report` writes neither record.** A person runs the command, pastes the text and commits the result, and the person who commits a record is the person who accepts it. `report --format json` carries both proposals: each confirmed reading has an `owner` member and an `obligation` member, and the `readings` member has an `evidence` member. Each of these is `null` where the report proposes nothing.

**Nothing gates on any of it.** [The check layer](../spec/check-layer.md#four-things-stop-a-sweep-from-gating-and-none-of-them-is-a-rule-that-somebody-keeps) names four mechanisms, and only one of them is an exit status. The sampler is its own crate, and that crate names `headwater-check` for the finding shape. So `headwater-check` can never name the sampler, and the compiler refuses the cycle. No commit gate and no continuous-integration job runs either half. No crate of this engine depends on a network client, so no build waits for a model.

**Neither half writes a byte.** `report` prints the front matter that would declare a proposed edge and writes none of it. It names the document at the `from` end of that edge, because that document is the one that carries the front matter. A relation that says `reciprocal: required` gets a second block, in the document at the other end. The name of that half follows the direction the proposal wrote. A proposal under a declared name owes the inverse name, and a proposal under an inverse name owes the declared name. That is the pair `relation.reciprocity.missing` computes, so a reader who pastes every block gets a corpus that rule passes. A symmetric relation and a relation that declares no reciprocity each get one block and one path. `report` names no document beyond the two ends of the edge it proposes, and a finding may compare more than those two. There is no `--write`, and this is the one verb of the write path that has none. A proposal an agent applies to itself is the act that [HW-OBL-0108](../obligations/0108-an-agent-writes-the-acceptance-stamp-of-every-document-in-this-corpus.md) records at the scale of a whole corpus.

**Both halves render the palette [HW-DR-0045](../decisions/0045-coloring-the-cli-and-where-the-banner-goes.md) rules on, when standard output is a terminal.** `plan` bolds its `##` headings and colors the paths it names. `report` colors a finding's severity, path, obligation and `fix:` label the way `headwater check` does, and dims the repeated labels beside a citation. `report --format json` never colors: a machine reads it. `--no-color` forces the plain text both halves already wrote before this decision. `--no-banner` is accepted and inert on both, the posture every verb takes.

## Preconditions

**`.headwater/taxonomy.lock` is there, for both halves.** `headwater taxonomy resolve` writes it. Both halves load the corpus through the lock, so a repository that never resolved gets 1 from either one.

**`.headwater/taxonomy.yml` reads, and it names the corpus root and the exclusions.**

**For `report`, the file an agent wrote is readable.** It is YAML, and a file that is not parses into a refusal rather than into an error.

**For `report`, the `taxonomy:` line of that file holds the digest the lock holds.** A file written against another taxonomy is refused whole, and the run still exits 0.

There is no precondition about a model, about a network, or about a plan having been run. `report` reads the file it is handed and asks the tree in front of it about the claims in that file.

## Options

| Option | Half | What it does |
|---|---|---|
| `--under <path>` | `plan` | The slice, as a path prefix under the repository root. The whole corpus by default. |
| `--governs` | `plan` | List pairs of a document and the anchor that it governs, suspect pairs first, in place of the documents of the slice. |
| `--sample <n>` | `plan --governs` | The number of pairs to list in total, as a whole number. The default is 20. All suspect pairs are listed, also when they are more than `<n>`. |
| `--seed <text>` | `plan --governs` | The text that orders the pairs that are not suspect. The default is the digest of the lock. |
| `--format text\|json` | `report` | The vocabulary. `text` is the default and the one a person reads. `json` is the finding shape that [the assurance model](../spec/assurance-model.md) declares, with the provenance and the evidence a sweep adds. |
| `--json` | `report` | The same artifact `--format json` writes, byte for byte, on both streams and with the same exit status. A command line that states both is refused, because two names for one target is a question answered twice. |
| `--root <path>` | both | The repository to read. It defaults to the working directory. |
| `--no-color` | both | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | both | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

**There is no `--strict`, and the parser refuses one.** `headwater sweep report <path> --strict` exits 1 and writes no report. [The check layer](../spec/check-layer.md) states the absence of a `--strict` that does anything. The parse states the absence of the word, so both readings of that sentence hold of this verb. [HW-DR-0033](../decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md) is the ruling, and `engine/crates/cli/tests/sweep.rs` holds the refusal.

## Exit status

**0 for every fact this verb states about a corpus, a file or a model.** That is the constraint rather than a leniency. `report` exits 0 with findings, exits 0 with every finding refused, and exits 0 when it refuses the whole file. `plan` exits 0 over a slice that holds no document, and `plan --governs` exits 0 over a slice that holds no pair. An exit status that carried any of those would put the output of a model on a build.

**1 for four reasons, and every one of them belongs to the caller.**

| The reason | Half | When it is decided |
|---|---|---|
| A flag that names a value has none after it. Or the command line holds a word this half does not read. Or the words after `sweep` are not `plan`, `report <path>`. Or `report` names one target twice, as `--json` beside `--format`. Or `--sample` or `--seed` is given without `--governs`. Or `--sample` is not a whole number | both | in the parse, before the verb is entered |
| `--format` names a target that is neither `text` nor `json` | `report` | first thing in the verb, before the file is opened |
| The file at the given path did not read | `report` | after the format is decided, before the corpus is loaded |
| The lock is absent, or a declaration under it did not read. An absent `--root` that can be a signed address gets another message, before the verb is entered: "`--root` takes the path of a repository. Nothing opens at this argument" | both | for `report`, after the return file is read and before it is parsed. For `plan`, before anything |

**The order of the three reasons inside `report` matters to a caller who reads a message.** `--format` is decided first, the path second, and the lock last. A `report` over an unreadable path in a repository that never resolved therefore names the path. [The check layer](../spec/check-layer.md#four-things-stop-a-sweep-from-gating-and-none-of-them-is-a-rule-that-somebody-keeps) carries the same three.

**The lock is the reason a reader is most likely to be surprised by.** The other two are errors a caller made in the command line. This one is a fact about the repository, and it reaches a caller who typed a command with nothing wrong in it.

**Standard output is empty on all four, because all four are refusals.** Each one is decided before anything is written, so the account is one English sentence on standard error. That holds for `--json` and for `--format json` alike, which is what [HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules. This verb has no reason for exit 1 that is decided after a report, which is the case `headwater check` carries and this one does not.

**Where each status is asserted.** `engine/crates/cli/tests/sweep.rs` starts the binary and holds all four rows above, including the third non-zero reason and the `--strict` that changes nothing. `engine/crates/sweep/tests/fixtures.rs` covers the intake as a library, which is where a refusal is decided, and it starts no process. So the refusal and the status it does not move are asserted in two places, one either side of the process boundary.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

**No environment variable reaches either half.** The slice is `--under`, the seed is `--seed` or the lock, the repository is `--root`, and the taxonomy is the lock.

**One variable reaches this binary, and neither half reads it.** `COLUMNS` says how wide the help and the report of `headwater check` are laid out. `engine/crates/cli/src/paint.rs` reads it, and only where the raw command line carries `--wide`, which both halves refuse because neither half lays anything out. That call is the one `std::env::var` under `engine/crates/` outside a test target.

There is no variable that names a model, a key or an endpoint, and there is nowhere for one to be read. No crate that the sweep verbs reach depends on a network client. The one crate with a client serves `taxonomy vendor` and `headwater releases` alone ([HW-DR-0075](../decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)).

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` | read, by both halves. |
| `.headwater/taxonomy.yml` | read, by both halves. |
| the corpus | read, by both halves. |
| `.headwater/imports/` | read, by both halves, where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | read, by both halves, where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| the path `report` is handed | read. |

**Neither half writes a file.** The briefing and the report both go to standard output, and standard error carries nothing on a run that reaches a report. There are two exceptions. The verb writes one line for [each key of the consumer declaration that the engine does not read](../spec/distribution-and-federation.md#consuming). It also writes one line when the corpus asks for another engine. There is no cache, so two runs of `plan` over one tree do the same work twice and write the same bytes.

## See also

[`headwater check`](headwater-check.md) is the deterministic half of the same reporting pipeline. It shares the finding shape and shares nothing else. No finding of this verb reaches a rule, a cache, a read set or an exit status of that one.

`.claude/skills/headwater-sweep/SKILL.md` is the instruction a model reads between the two halves in this repository. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=accepted_deviation note=how this repository runs the two halves -->

[The command surface](README.md) lists every verb this binary dispatches, and it marks the ones that no contract describes. `headwater generate` writes it.

[The check layer](../spec/check-layer.md#where-the-llm-coherence-sweep-fits) states where the sweep sits and what stops it from gating. [The assurance model](../spec/assurance-model.md#discharging-coherence-obligations-the-assisted-sweep) states the obligations a sweep discharges and the finding shape it borrows. [The engine architecture](../spec/engine-architecture.md) states the grammar of both halves.
