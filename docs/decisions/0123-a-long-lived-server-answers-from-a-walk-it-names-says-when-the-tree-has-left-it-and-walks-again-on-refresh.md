---
id: HW-DR-0123
status: current
status_since: 2026-12-01
summary: "Every answer of a long-lived headwater mcp names its walk. A stale walk that the server can see says so and names refresh. A write or a refresh ends the walk, and not the server."
last_verified: 2026-12-01
title: "123 — A long-lived server answers from a walk it names, says when the tree has left it, and walks again on refresh"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-SPEC-ai-integration
    - HW-DR-0007
    - HW-DR-0102
    - HW-OBL-0028
    - HW-OBL-0004
  governs:
    - engine/crates/query/src/mcp.rs
    - engine/crates/query/src/mcp/stale.rs
---

# 123 — A long-lived server answers from a walk it names, says when the tree has left it, and walks again on refresh

## Context

[AI integration](../spec/ai-integration.md#what-a-check-tool-decides-and-where-each-decision-is-taken) stated two sentences about `headwater mcp`. The first was "The corpus is walked once, before the server accepts a message." The second was "A call that moves a byte of the checkout ends the server." No decision record carried either sentence. [HW-DR-0007](0007-scope-of-the-mcp-surface.md) names the tool classes only. [HW-DR-0102](0102-an-editor-integration-starts-headwater-mcp-for-each-query-and-does-not-embed-the-library.md) gives the stale walk as one reason for its ruling and does not rule on the MCP server.

Together the two sentences made two faults, and #2195 reported both:

- **The silent fault.** An edit outside the protocol, by an editor, `git` or another agent, moves the tree. Six read tools then answered from the start-up walk, and nothing in an answer said so. [HW-OBL-0028](../obligations/0028-a-run-cannot-report-the-corpus-tree-because-nothing-computes.md) measured this fault: a server started before an edit reported 28 findings where a fresh run reported 30.
- **The loud fault.** A server that wrote with `new` or `fix` answered every later call with `-32000` and the text "Start another server". An agent that drafts a document and then checks it had to restart its client.

The owner ruled on 2026-12-01, in session, and the ruling is quoted on #2195: "refresh + stale notice". A `refresh` tool starts a new walk. A walk digest lets a stale answer carry a notice. The server walks again after its own write.

The adjudication of #2195 measured the costs on this repository. A full load took 0.42 to 0.51 seconds over 5 runs. A metadata scan of `docs/` and `.headwater/` took 1.8 ms over 1,580 files. A SHA-256 of the same files took 42.7 ms.

## Decision

**The rule for any long-lived server of this engine has three parts.**

1. Every answer names the walk it comes from.
2. A server never answers from a walk that it knows is gone.
3. A server announces a walk that it can see is stale, in the answer.

**For `headwater mcp`, the specification sentences change.** "The corpus is walked once, before the server accepts a message" becomes "The corpus is walked once for each refresh". "A call that moves a byte of the checkout ends the server" becomes "A call that moves a byte of the checkout ends the walk". The clock stays fixed for the life of the server, and only `--now` at start-up sets another date.

**Each part of the rule has one mechanism in the MCP server.**

- **The walk is named.** Every read answer carries `_meta.headwater` with the census tree digest and the lock digest of its walk. The tree alone is not enough. A file under `.headwater/` moves what the checks read and not the census rows. So an edit to the taxonomy leaves the tree digest where it was.
- **A stale walk is announced.** Before each load, the server records the modification time, the size and the inode of each file. On each read, it compares the read set with that record. The read set is the corpus root with the declared exclusions skipped, and the paths the load read beside it. The lock of a corpus that a live `harvests` entry reads from outside the root is not in it ([HW-DR-0127](0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). `.headwater/cache` is never part of it. A difference fills `_meta.headwater.stale` with each path edited, added and deleted. The answer then ends with a block that names `refresh`.
- **A gone walk is never answered from.** `refresh` is a read tool that takes a new walk. It answers the tree and lock digests before and after, and each path that moved. A refresh that cannot load answers the load error. The server then refuses every call except `refresh` with `-32000`, and the text names `refresh` and quotes the error. A call after a write that moved a byte takes a new walk first.

**A call compares metadata, and only a refresh compares content.** A metadata scan costs about 2 ms on a call, which is 0.4% of a load. A content digest costs about 40 ms, which is 9% of a load. A refresh compares the census rows of the two walks, and each row carries the digest of the bytes it read.

**The walk goes in `_meta` and not in `structuredContent`.** The [interface page](../interfaces/headwater-mcp.md) binds the structured content of `route`, `governing_docs_for_path` and `kinds` to the bytes that their verbs write. The notice is the last content block, so the first block keeps its bytes for a client that reads only that block.

**#1587 cites this record.** #1587 asks for an amendment of HW-DR-0102 that states how a long-lived server stays equal to a fresh `headwater check`. The language server turns on unsaved buffers and save events, which nobody has designed or measured. This record states the general rule and the MCP mechanism, and the HW-DR-0102 amendment cites it for the language server.

## Consequences

- **What metadata cannot see stays silent.** A rewrite that keeps the time and the size, such as `touch -r` or `rsync -t`, raises no notice. Two writes of one size inside one tick of a coarse clock raise none either. A code file that an anchor binds is outside the read set, so an edit to it raises no notice. Each of these was silent before this record too, and a refresh reads all of them.
- **A content digest on each call is not the default.** It costs about 40 ms. Where an adopter needs no false negatives, that is a switch to add, and this record does not add it.
- **The `check` tool keeps its member name.** Its JSON member `changed_since_start` now names the files changed since the walk the server holds, which is the start-up walk until the first refresh.
- **The write tools have one more effect.** A write ends the walk and not the session, so [HW-OBL-0004](../obligations/0004-working-tree-write-tools-have-no-measured-effect.md) measures a different treatment if it measures one.
- **The recorded transcript moves on a fixture edit.** Each read answer in `fixtures/query.mcp` carries the tree digest of the fixture tree, so an edit to a fixture document re-records that file.
