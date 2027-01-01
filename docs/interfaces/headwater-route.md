---
id: HW-IFACE-headwater-route
status: current
status_since: 2026-09-06
summary: "How a task description becomes ranked document pointers, when routing stays silent, and what the budget limits."
last_verified: 2026-12-25
title: "headwater route"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/route.rs
    - engine/crates/query/src/lib.rs
    - engine/crates/query/src/route.rs
    - engine/crates/query/src/json.rs
---

# headwater route

## Synopsis

    headwater route [<task description>] [--path <path>]... [--budget <n>] [--json] [--root <path>]

Every word after `route` that is no option, and no value of an option, forms the task description. `--path <path>` names one path whole, and a caller can give it more than once. A call gives a task description, one `--path` or more, or both.

## Description

`headwater route` matches a task description to declared purposes, then ranks document pointers under those purposes. It reads summaries, facet values, paths and governance anchors. It does not search document bodies.

A task that names a governed source path receives the documents that govern that path before lexical ranking. Other tasks first match terms against declared purposes, then require a separating term to reach a document. This confidence gate prevents a common term from producing a guessed pointer.

**A task that repeats the declared name of a document receives that document before lexical ranking.** The name is the facet in the `name` role. The verb removes one leading word that holds only digits, as in `12 — Migration path`. The remaining name names its document when the task holds its words in the same order, next to each other. The verb compares words, not characters, so case and punctuation do not prevent a match. A name of fewer than two words names nothing. The purpose gate does not apply to this step, so a title query reaches its own record whatever purposes the task matches. [HW-DR-0109](../decisions/0109-a-task-that-repeats-the-declared-name-of-a-document-names-that-document.md) rules this.

**A task that writes the identifier of a document receives that document before lexical ranking.** The identifier can be live or former. The verb reads each word of the task without the prose around it, as it reads a path. So it removes a trailing period, brackets, a comma, a possessive `'s` and a `:<line>` suffix. The first reading that equals an identifier in the index names its document. The match is exact, and it keeps case, so `hw-dr-0068` names nothing. A former identifier is a value from the facet in the `former_identifier` role, and it names the document that lists it, as [authoring and lifecycle](../spec/authoring-and-lifecycle.md) requires. The purpose gate does not apply to this step. [#2025](https://github.com/headwater-ai/headwater/issues/2025) rules this.

Route does not follow a call or an import. A document that governs only a file which calls or imports the named path gets no pointer through that call. To reach that document from the named path, its author declares `governs` over the called file too. Route reads summaries, facets, relations and code-path anchors, which is the read set of [AI integration](../spec/ai-integration.md#intent-time-routing), so it holds no call graph.

The default budget is five ranked pointers. The budget never removes an anchored, identified or named pointer. But each one takes a place that a ranked pointer would otherwise take. The report states how many ranked pointers the budget withheld. The anchored pointers come first, then the identified and named pointers, then the ranked pointers. Derived reading precedence orders the identified and named pointers among themselves. A document that is both anchored and named, or both anchored and identified, is offered once, as anchored. A document that is both identified and named is offered once, as identified.

**The report states how many of the ranked documents carry no summary** ([#2464](https://github.com/headwater-ai/headwater/issues/2464)). A summary is the value of the facet in the `scent` role, and a value that holds only white space counts as no summary. The count reads every document that the lexical step ranked, before the turns and before the budget. It does not read only the offered pointers. A summary can raise the rank of a document, so the offered pointers can hide the gap. An anchored, identified or named document is not ranked, so the count does not read it. When more than half of the ranked documents carry no summary, the text report prints one dim line after the pointers, for example `3 of 4 ranked documents carry no summary, so the route read only their paths and facet values`. The line writes the facet by its declared name. Where the taxonomy declares no facet in the `scent` role, the line says so and gives the number of ranked documents. The line states a count, and never a score or a confidence. In JSON, the `summaries` member is an object with `ranked` and `without`. The member is present on every run, and both numbers are 0 when the route ranked nothing. A summary helps a pointer to rank, so write the `summary` of each document before you rely on `route` and on the intent hook. The pointers and the silence token do not change.

The matched purposes take turns at the budget, highest score first, and each offers its best remaining document at its turn. Inside one purpose, the kinds that serve it take turns the same way. So a task that matches several purposes receives pointers from several kinds. [HW-DR-0070](../decisions/0070-the-matched-purposes-take-turns-at-a-route-budget-and-each-pointer-states-what-reached-it.md) rules this.

Each pointer states what reached it. An anchored pointer names the paths of the task that it governs. An identified pointer gives each identifier that the task wrote, and it tells a former identifier from the live one. A named pointer gives the words of its name that the task repeats. A ranked pointer names the distinctive task terms that reached it. It also gives its rank in the order by score before the turns. The text report prints this on a dim line under the pointer. No pointer carries a score or a confidence.

**A pointer to a document that nobody accepted says so, in one of two wordings.** The text report gives such a pointer a bracket after the summary. For a document whose warrant is `asserted`, the bracket is `[asserted: nobody accepted this document]`. For a document whose declared warrant is outside the four values of [authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires), the bracket is ``[warrant `<value>` is not one of the four values: no acceptance is read from it]``, with the value as written. In JSON, both pointers carry `unwarranted: true`, and no member states the value. A document that declares no warrant, or a `warrant` key with no value, gets no bracket and `unwarranted: false`.

**A pointer to a document that is not in force says so, and names what replaced it.** The route keeps the document and its rank, because a replaced record can be the only answer to a question about an old choice. The text report adds a second bracket at the end of the line. For a replaced document, the bracket is `[<state>: replaced by <identifier>, <path>]`, such as `[superseded: replaced by ACME-DR-0002, docs/decisions/0002-queue.md]`. For a chain of replacements, it names the live end of the chain. When the chain has no live end, it names the direct successor and adds `, not in force`. For two replacements, `; ` divides them. For a document with no landed replacement, whose state is not a live one, the bracket is `[<state>: not live, and no replacement in force is named]`. It does not say that nothing replaced the document, because the link can be absent, can fail to resolve, or can come from a draft. A draft gets that bracket too. No bracket means that the document is live, that it states no state, or that its facet does not admit the state. The engine reads the role of the state and never its name. It reads a replacement from a relation that declares `on_target.set_state`, when the successor is past its initial state. The state that the relation sets must not be live or initial, because a relation that sets a live state puts its target in force. So a document is marked before `headwater check --fix` moves its state. [HW-DR-0198](../decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md) records the ruling.

In JSON, each pointer holds `live`, which is `false` for a marked document and `true` for every other one. It also holds `replaced_by`, a list with one object for each replacement. Each object holds `path` and `live`, and `id` where the replacement has an identifier. That `live` is `false` when the replacement is not in force either. The list is empty when no landed edge names a replacement. `state` is the state as the document writes it, and it is absent where the document states none that its facet admits. The three members arrived in version `1.5` of the document.

Text prints the task, matched purposes, pointers with their evidence and any silence reason. JSON carries those values, a stable silence token where appropriate and the text report from the same run. Silence is a result, not a failure.

**No control character that a document supplies reaches the text that this verb writes, and no character that reorders or breaks a line** ([#2069](https://github.com/headwater-ai/headwater/issues/2069), [#2442](https://github.com/headwater-ai/headwater/issues/2442)). A file name, an identifier and every other value from a document can hold such a character. A terminal or a CI log reads one as an instruction. The text report on standard output and every refusal on standard error write each one as visible backslash text. For example, a line feed is `\n`, an escape is `\x1b` and a right-to-left override is `\u{202e}`. [HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) lists the set. A value that opens with `::` has its first colon written as `\x3a`, so it cannot open a workflow command in a CI log. A backslash itself is not escaped, as in [`headwater check`](headwater-check.md). `--json` writes each value with the string escape of JSON, so a parser gets back the exact value.

A task can name a path that the governed scope admits and that no document governs. A word of the task is read as the path it names as written, where the tree holds that path. A file named `src/a:b.rs` or `src/notes.` is never read as a shorter path. Where the word as written names nothing, the verb reads it without the prose around it. That prose is a trailing period, brackets, a comma, a possessive `'s` and a `:<line>` suffix. It first takes the first reading that the tree holds. Only when the tree holds no reading does it take the first reading that an edge reaches. So a `**` edge that admits `write.sh's` as a string does not win over the file `write.sh` on the tree. If no reading qualifies and something had to come off, the word names no path. A URL names no path. A word of a task never holds a space, and it loses the punctuation at its two ends. So the task `src/a b.rs` names `src/a` and `b.rs`. `notes~` names `notes` and `_config.yml` names `config.yml`, also where the tree holds a file with the name as written. The MCP `route` tool holds no tree, so it reads a word through the edges alone. It keeps the longer reading that a glob edge admits. A path that reaches its file through a symlink inside the root is also read as that file ([#1433](https://github.com/headwater-ai/headwater/issues/1433)). The documents that govern the file are named, and an ungoverned path is reported as the file and never as the link. A link that dangles, loops or leaves the root is read as written.

**`--path <path>` is how a caller names a path exactly** ([#2649](https://github.com/headwater-ai/headwater/issues/2649)). To find the path, the verb reads the value as one path. It reads the segments of the value as it reads the segments of an anchor. A `.` segment and an empty segment go, and a `..` segment takes the segment before it. A value that opens with `/`, or that goes above the repository, names no path. It does not split the value at a space, and it takes no white space and no punctuation off the two ends. White space at an end is part of the path, so `src/tail ` with a last space is not `src/tail`. A `\` separates segments on Windows only. On every other host a `\` is a character of a name. So `src\main.rs` is one name there, and it is not `src/main.rs`. So the verb reads no possessive, no `:<line>` suffix and no URL in the value, and it does not ask the tree which reading to take. The path is an anchor when an edge reaches it, and the symlink rule above applies to it. An edge can also reach a path when nothing is there. The relation must admit a path of the tree, and the target must be that one whole path, with no wildcard ([#2652](https://github.com/headwater-ai/headwater/issues/2652)). The verb reads the target as the resolver reads it, so a target can open with `{root}` or `{root:<id>}` ([#2716](https://github.com/headwater-ai/headwater/issues/2716)). The relation can admit other kinds of target too. An edge whose relation admits documents alone reaches no such path. That edge binds nothing, and [`headwater check`](headwater-check.md) still reports it as unresolved. The route names its document, so a caller that deletes a file learns which document named it. The pointer is `by` `anchor` in the JSON document, as for a bound edge, and its `suspect` array is empty. A dead pattern, and a list with a dead member, reach no path. A word of a task reads such a path by the same rule. The value also gives its words to the lexical step, after the words of the task description. So the ranked pointers are those that the same text gives as a task. The identifier step and the name step read that text too, word by word. So a value that holds an identifier as one of its words also names the document of that identifier. `task` in the JSON document is the task description and then each value, with one space between them. A caller that holds a path and no prose, such as a hook, uses `--path`. The moments of [`headwater hook`](headwater-hook.md) that ask about a path use it.

A word names an ungoverned path when five conditions hold. The word holds a `/`, and a scope pattern admits the path. A `--path` value needs no `/`, because the caller said that it is a path, and the other four conditions apply to it. The path is not a directory on the tree, git does not ignore it, and no governing edge reaches it. For each such path, the report states that the path is in the governed scope and that nothing governs it. It also prints the front-matter lines that declare the edge. It prints them once for each relation that governs and whose target admits the anchor kind of the scope pattern.

**The report proposes no edge where the engine normalizes the path to another path.** The engine normalizes a target before it compares the target with a path. So where white space ends the path, for example, a target written as the path names another path. The report then prints no front-matter lines, and it gives the path that the target is read as. It also says that a pattern that matches the path can govern it. When the normalization refuses the path, the report says that no target written as the path can name it. Where no relation that governs takes the path as a target, the report states that fact alone, for every path. The normalization is the one test of the path itself. The report does not test how YAML or a pattern reads the characters of a name. So a name that holds a space and then `#` still gets the front-matter lines, although YAML ends the value before the `#`.

The route writes nothing. A path outside the scope gets no such line. In JSON, the `ungoverned` array carries one object for each such path, with its `path` and its `relations`. The member is present on every run, and it is empty when no word and no `--path` value names such a path. The pointers and the silence token do not change.

An anchored pointer can govern a named path through an edge that records a `verified_revision`. When the revision that the edge reaches now differs from the recorded one, the edge is suspect. The text report then prints one dim line under the pointer for each suspect edge. The line names the edge target and both revisions, and it says that `headwater check` reports the edge. An edge with no recorded revision is never suspect here. An edge whose target has no revision, such as a literal directory, is never suspect here. `headwater check` makes the same comparison, from the same function.

In JSON, each pointer carries an `evidence` object. Its `by` member is `anchor`, `identifier`, `name` or `terms`. With `identifier`, `identifiers` lists the identifiers that the task wrote, in task order, after the prose around each word came off. A value in the list that differs from the pointer's `id` is a former identifier. The `identifier` value arrived in version `1.3` of the document, so a `1.2` document never carries it. Version `1.4` changed nothing in this document. It added `siblings` to the document of [`headwater explain`](headwater-explain.md), and the two documents carry one version. With `name`, `words` lists the words of the name, less the leading number, that the task repeats. The `name` value arrived in version `1.1` of the document, so a `1.0` document never carries it. With `anchor`, `anchors` lists the named paths that the document governs. `suspect` lists the suspect edges from that document to those paths, as objects with `target`, `verified` and `current`. The array is present on every anchored pointer, and it is empty when no edge is suspect. With `terms`, `terms` lists the terms that reached the document. `rank` is its place in the order by score, counted from 1, and `of` is the length of that order.

## Preconditions

The repository must carry a readable `.headwater/taxonomy.lock`, consumer declaration and corpus. The corpus is loaded through the resolved taxonomy.

A call must give a task description or one `--path`. A call with neither is refused before the corpus is loaded. A route offers a ranked pointer only when the task holds a word of two characters or more. It offers a pointer without such a word when the call names a path that a document governs, an identifier or a declared name. So `headwater route x.c` gives the documents that govern `x.c`, although no part of `x.c` has two characters. With no such word and no such pointer, the route is silent with `no_terms`.

## Options

| Option | What it does |
|---|---|
| `--path <path>` | Name one path whole, with no split at a space, and with no white space and no punctuation taken off its ends. A caller can repeat it. |
| `--budget <n>` | Set the maximum number of ranked pointers. The default is 5. |
| `--json` | Write the route as a machine-readable JSON document. |
| `--root <path>` | Select the repository to read. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

`--format` is not an option of this verb. `--wide` is refused because the verb prints no help layout. Global `--help`, `--version`, `--build-label` and `--no-banner` are answered before the verb runs.

## Exit status

**0** means that the task was evaluated, whether pointers were offered or the route was silent.

**1** means that the call gave no task and no `--path`, an option was invalid, or the repository could not load. A silent route writes its normal report and still exits 0.

**All three reasons for exit 1 are refusals, so standard output is empty on every one of them.** Each is decided before anything is written, and the account is one English sentence on standard error. That holds under `--json` as under the report a person reads, which is what [HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

No environment variable reaches this verb. The task, the paths, the budget and the repository come from the command line, and the graph and corpus come from the tree.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` | Read for the taxonomy and graph declarations. |
| `.headwater/taxonomy.yml` | Read through the consumer loader. |
| The corpus | Read for typed documents, summaries, facets, paths and edges. The verb reads each Markdown file up to the end of its closing front-matter fence and reads no body ([#2225](https://github.com/headwater-ai/headwater/issues/2225)). It walks the tree that `headwater check` walks, with the same exclusions. It takes no digest of a file. A file with no closing fence is read to its end. A file whose front matter is UTF-8 and whose body is not is the one file that this verb and `headwater check` read differently. `headwater check` reports it as not text, and this verb resolves it from its front matter, because it never reads the bytes that are not text. So this verb can offer such a file, and `headwater check` counts it as no node. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus and it derives no export. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |

The verb writes no file.

## See also

[`headwater explain`](headwater-explain.md) reads the derivation and requirements of one pointer.

[AI integration](../spec/ai-integration.md#intent-time-routing) defines purpose matching, confidence gating, anchors and the pointer budget.

[`headwater mcp`](headwater-mcp.md) serves the same route read through a JSON-RPC tool.
