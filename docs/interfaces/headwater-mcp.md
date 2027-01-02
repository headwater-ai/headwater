---
id: HW-IFACE-headwater-mcp
status: current
status_since: 2026-09-06
summary: "How the stdio MCP server exposes read tools and optional writes, names its walk in every read answer, and replaces a stale walk on refresh."
last_verified: 2026-11-24
title: "headwater mcp"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/query/src/mcp.rs
    - engine/crates/query/src/mcp/stale.rs
    - engine/crates/query/src/lib.rs
    - engine/crates/query/src/kinds.rs
    - engine/crates/census/src/walk.rs
  traces_to:
    - HW-DR-0118
    - HW-DR-0123
---

# headwater mcp

## Synopsis

    headwater mcp [--now <date>] [--write] [--root <path>]

The server reads JSON-RPC messages from standard input and writes one response per request to standard output.

## Description

`headwater mcp` starts the agent-facing surface of the same library as the command line. It walks the corpus, fixes the date once and then answers MCP requests from the walk that it holds. A call of `refresh`, or the call after a write, replaces the walk ([HW-DR-0123](../decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md)). The date does not change.

The default server registers eight read tools: `route`, `explain`, `related`, `resolve_identifier`, `governing_docs_for_path`, `check`, `kinds` and `refresh`. The `check` tool takes one format from `text`, `json`, `sarif` or `markdown`. The `kinds` tool takes one format from `text` or `json`, and it has no default. It answers the bytes that [`headwater taxonomy kinds`](headwater-taxonomy.md#description) writes over the lock that the server started with, and one renderer writes both. Its `structuredContent` is the document that `headwater taxonomy kinds --json` writes. Four of the other five read tools take the target or task named by their command-line counterparts. `governing_docs_for_path` takes a code path, and its `structuredContent` carries the documents that govern the path as pointers. The `explain` tool answers for a code file too ([#2063](https://github.com/headwater-ai/headwater/issues/2063)). It gives the text answer that [`headwater explain`](headwater-explain.md#description) gives for that file, and it writes no `structuredContent`. The `explain`, `related` and `governing_docs_for_path` tools read a path as [`headwater explain`](headwater-explain.md#synopsis) reads it, relative to the root that the server started over ([#1227](https://github.com/headwater-ai/headwater/issues/1227), [#1249](https://github.com/headwater-ai/headwater/issues/1249)). So `./x`, `a/../x` and an absolute path under the root get the answer that `x` gets. For a path outside the repository, each of the three tools answers with the sentence that the verb writes. That sentence is "`<path>` is outside this repository, or is not a path it can read". A path through a symlink that leads out of the root is outside the repository. For a path through a symlink inside the root, `governing_docs_for_path` and `route` name the documents that govern the file it reaches. [`headwater route`](headwater-route.md) gives the same answer ([#1433](https://github.com/headwater-ai/headwater/issues/1433)). When `governing_docs_for_path` refuses a path, its `structuredContent` is `{"pointers": []}`. A census row can be one that the walk could not read. For such a row, the `explain` tool answers with the refusal of [`headwater explain`](headwater-explain.md#preconditions). The `related` tool answers with the same sentence, with `related` as the verb, so it ends "so `related` prints nothing". Each answer is a normal content block and not a tool error. `governing_docs_for_path` takes a code path and not a document. It does not open a named pipe, a socket or a device under the root. When no document governs such an entry, the answer is "no document governs <path>", and `structuredContent` is `{"pointers": []}` ([#1366](https://github.com/headwater-ai/headwater/issues/1366)).

`route` and `governing_docs_for_path` put their answer in `result.structuredContent`, and that member is the machine contract of both tools ([#1248](https://github.com/headwater-ai/headwater/issues/1248)). A client reads the pointers from `structuredContent.pointers`. Each element holds `path`, `kind`, `unwarranted`, `live` and `replaced_by`, and it holds `id`, `name`, `purpose`, `summary` and `state` where the document declares them. A document that is not in force has `live: false`, and `replaced_by` names what replaced it. The [route contract](headwater-route.md#description) gives the three members `state`, `live` and `replaced_by`, and the bracket that the text of `route`, `governing_docs_for_path` and `resolve_identifier` prints for them. No tool leaves such a document out ([HW-DR-0198](../decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md)). A `route` element also holds `evidence`, which states what reached it and names any suspect edge. From `json::VERSION` `1.3`, its `by` can be `identifier`, and the [route contract](headwater-route.md#description) gives the members. The server adds no newline to a string under `structuredContent`, whatever its length. A newline that the author wrote, in a summary or in the task, is data, and the server carries it through as it is.

For `route`, the member is the document that [`headwater route --json`](headwater-route.md) writes for the same task, less its `text` member. That `text` is the report folded at 80 columns for a terminal, so the MCP answer does not carry it. The server takes the member after it removes the paths that git ignores, so `ungoverned` never names an ignored path. The other members are `version`, `task`, `terms`, `separating`, `distinctive`, `anchors`, `matched`, `withheld`, `ungoverned` and, for a silent route, `silence`. `json::VERSION` gives the version of their shape. For `governing_docs_for_path`, the member is `{"pointers": [...]}`.

The text block is for display only. The server never folds it, so a pointer takes one line unless its own summary or name holds a newline that the author wrote. The first line repeats the task, and a newline in the task shows there as well. So the text block is not a parse target. A path can hold ` (`, a summary can hold any word, and a line can end where the author put a newline. A client shows the text block as it is, and takes the pointers only from `structuredContent.pointers`. The server announces protocol `2024-11-05`, which does not define `structuredContent`, so a client that reads only that protocol ignores the member.

Every read answer carries `result._meta.headwater`, which names the walk behind the answer. Its `tree` member is the census tree digest of the walk, and its `lock` member is the lock digest. Its `stale` member is `null` while no file that the walk read has changed on disk. One file is outside that comparison: the lock of a corpus that a live `harvests` entry reads from outside the root. A change to that lock leaves `stale` at `null`, and `refresh` reads the lock again. Otherwise `stale` holds three lists of paths: `changed`, `added` and `deleted`. A stale answer also ends with one more text block, which names `refresh`. The first block keeps its bytes, and `structuredContent` does not carry the walk.

The server compares the modification time, the size and the inode of each file with a record that it took before the walk began. The files it compares are each corpus root without the declared exclusions, `.headwater/` without `.headwater/cache/`, and each harvest and imports path. A rewrite that keeps the time and the size is not seen, and neither is an edit to a code file. A `refresh` reads both.

`refresh` takes no argument. It walks the tree again. It answers the tree and lock digests before and after in `structuredContent.before` and `structuredContent.after`, and each path that moved in `structuredContent.changed`. A path moves when its census row arrives, leaves or changes class or bytes, or when a file under `.headwater/` arrives, leaves or changes. A refresh that cannot load answers the load error with `isError` set to `true`. Every later call except `refresh` then receives a JSON-RPC `-32000` error that names `refresh` and quotes the error. No answer comes from the walk before. A refresh that loads ends that state.

The `json` format of `check` names its member `changed_since_start`. It lists each regular file under the root that is new or edited since the walk that the server holds. So it moves when a refresh replaces the walk.

`--write` also registers `new` and `fix`. `new` takes a kind, title and optional array of relation strings. It writes no `drafted_by`. Its caller is a client agent, and the git identity of the root names the person whose checkout the agent runs in ([HW-DR-0118](../decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md)). `fix` takes one output format. The `fix` tool passes no change, so it writes no `verified_revision` stamp onto a suspect edge. To record a stamp, run `headwater change` and then `headwater check --fix --change` from a terminal, as [the `headwater check` contract](headwater-check.md) states. No tool commits, pushes or merges, and the default server registers no tool that writes.

A write tool returns the account and artifact as separate content blocks. A call that moves a byte ends the walk, and the next call walks the tree again before it answers. If that walk does not load, the server refuses every call except `refresh` with `-32000`, as a failed refresh does. A refused write or a write that lands no byte does not end the walk.

The transport uses one JSON object per line. Notifications produce no response. Unknown methods and invalid tool arguments produce JSON-RPC errors. Tool descriptions state read-only and destructive hints, but registration is the boundary that controls which tools exist.

## Preconditions

The repository must carry a readable `.headwater/taxonomy.lock`, consumer declaration and corpus. The server loads these before it accepts a message. One case is different: the server of the agent plugin in a directory with no declaration. [Environment](#environment) states it, and no other part of this page applies to it.

The host must provide a date, or `--now` must provide one in `YYYY-MM-DD` form. The server uses that date for its whole session.

The process must have readable standard input and writable standard output. The server does not need a network endpoint or a model.

## Options

| Option | What it does |
|---|---|
| `--now <date>` | Fix the date for every check and write in this server session. |
| `--write` | Register the working-tree `new` and `fix` tools. It does not register commit, push or merge tools. |
| `--root <path>` | Select the repository to load and serve. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. Every response this server writes is JSON on stdio, which carries no color at all. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

`--wide` is refused because the server prints protocol responses rather than help. Global `--help`, `--version`, `--build-label` and `--no-banner` are answered before the server runs.

## Exit status

**0** means that the server started and returned when standard input closed. Tool findings and JSON-RPC errors do not change this process status.

**1** means that the command line, date, taxonomy, consumer declaration or corpus could not load. A protocol error is carried in the response with its JSON-RPC code.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

| Variable | What it does |
|---|---|
| `HEADWATER_PLUGIN` | With a value, and with no `.headwater/taxonomy.yml` under the root, the server starts with an empty tool list. It answers the handshake, loads nothing, and exits 0 when standard input closes. |

[The agent plugin](headwater-init.md#the-agent-plugin) sets this variable, because its server starts in each repository of a person ([#2576](https://github.com/headwater-ai/headwater/issues/2576)). Claude Code keeps the failure of a plugin server for some minutes. So a server that failed in one repository was absent in the next one. Where the declaration is there, the variable changes nothing, and a taxonomy that does not load still gives exit status 1. The plugin starts this verb through `sh`, which takes [the build that the repository pins](headwater-hook.md#the-folder-of-engine-builds). No other environment variable reaches this verb. The date, write consent and repository come from the command line, and all other inputs come from the loaded tree and protocol messages.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` | Read at start-up and at each new walk. |
| `.headwater/taxonomy.yml` | Read at start-up and at each new walk, through the consumer loader. |
| The corpus | Read at start-up and at each new walk, for every registered tool. Its file metadata is read on each read call, to see whether the walk is stale. |
| `.headwater/imports/` | Read at start-up and at each new walk where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read at start-up and at each new walk where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read at start-up and at each new walk where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. The load reads no document of that corpus. The `check` tool reads them on each call, as [`headwater check`](headwater-check.md#files) does. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| `.headwater/corpora.yml` at the top level of the git work tree | Read at start-up and at each new walk. A corpus that somebody adds to the repository while the server runs is found at the next walk. The repository file ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). Its `skip:` list names each corpus that the search for corpora leaves out, by a path from the top level. Its `allow:` list holds each dated exception to `corpus.identifier.clash`. An absent file is an empty file. A file that does not read skips nothing and allows nothing, and `corpus.search.unread` reports it. The verb never writes it. |
| `.headwater/taxonomy.lock` of each other corpus in the git work tree | Read at start-up and at each new walk. A corpus that somebody adds to the repository while the server runs is found at the next walk. The search asks git for each `.headwater/taxonomy.lock` and each `.headwater/taxonomy.yml` that the index tracks, or that is untracked and not ignored. The verb reads the identifier schemes of each lock and no document of that corpus. A corpus on the skip list is not read. The search does not run where the corpus root is in no git work tree. It also does not run where git ignores the root or the skip list names it. The verb then reads no other lock. |
| Documents and `.headwater/capture-cost.jsonl` | Written by `new` when `--write` is enabled. |
| Documents | Written by `fix` only when a derived patch lands. |

The default server writes no file. A write-enabled server takes a new walk on the call after each call that moves a byte.

## See also

[`headwater route`](headwater-route.md) and [`headwater explain`](headwater-explain.md) document the terminal reads served by this protocol.

[AI integration](../spec/ai-integration.md#what-the-server-may-do-and-the-axis-that-decides-it) defines the query, working-tree write and landed-write classes.

[Queries and explain](../subsystems/queries-and-explain.md#mcp) defines the MCP transport boundary.
