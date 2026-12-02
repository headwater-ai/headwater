---
id: HW-DR-0126
status: current
status_since: 2026-12-02
summary: "A `source-tree` target `path#name` ends at the lines between the engine's own `headwater:region name` and `headwater:endregion name` markers, read in any language. Its digest covers those lines alone, it is a node apart from the file, and no existing stamp moves."
last_verified: 2026-12-02
title: "A governs edge can end at a region of a file that the engine's own headwater:region markers bound"
relations:
  constrains:
    - HW-DR-0074
  traces_to:
    - HW-OBL-0061
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
---

# A governs edge can end at a region of a file that the engine's own headwater:region markers bound

## Context

[HW-DR-0074](0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) makes a `code_path` anchor a pattern over the tree. The finest thing it names is one file. The digest of a `source-tree` edge is a manifest over the whole bytes of each file that the edge matches ([the `headwater check` contract](../interfaces/headwater-check.md)). So an edit anywhere in a file marks each edge onto that file suspect.

That is too coarse for a large file. On 2026-12-02, `engine/crates/cli/src/main.rs` holds 8,748 lines, and at least 30 documents govern it. Each edit to the file marks all of those edges suspect, also when the edit is far from the lines that a document describes. Issue [#2102](https://github.com/headwater-ai/headwater/issues/2102) asks for an edge that ends at a part of a file.

Before this record, `#` had no meaning in a `source-tree` target. `normalize` splits on `/` only, so `path#name` named a file whose name holds `#`. On 2026-12-02, 0 of the 398 `governs` halves of this corpus hold a `#`, so a meaning for `#` breaks no edge that exists.

The owner ruled on the form on 2026-12-01, on the issue: "headwater:region". The engine owns the markers `headwater:region <name>` and `headwater:endregion <name>`, and it reads them by line in any language. The owner rejected two other forms: a marker pair that an adopter configures, and the `#region` conventions of editors.

## Decision

**A target `<path>#<name>` on a `source-tree` anchor names a region of the file at `<path>`.** The name starts with an ASCII letter or digit, and holds only ASCII letters, digits, `_`, `.` and `-`. The resolver normalizes the whole target first, by the rules of `normalize`. Then it splits the text at its last `#` when a name follows that `#`. A name holds no `/`, so a `#` in a directory name is never a region. Any other `#` stays a literal character of the path. So a file whose name ends in `#` and a name cannot be a target. No target of this corpus has that shape. `split_region` in `engine/crates/graph/src/anchors.rs` is the one statement of this grammar, and the resolver and the graph both call it. This is the normalization rule for the fragment that [HW-OBL-0061](../obligations/0061-an-anchor-resolver-normalizes-and-nothing-states-how.md) asks a resolver to state. That obligation is wider than this grammar, so it stays open.

**The markers are the engine's, and the reader is language-neutral.** A line that holds the token `headwater:region`, then at least one space or tab, then the name, opens the region. A line that holds `headwater:endregion` and the name in the same form closes it. The token starts the line, or it follows a byte that is not an ASCII letter, a digit or `_`. The reader splits the bytes on newlines. It loads no parser and no comment syntax. So a marker works in a file of any language, and in a file that is not UTF-8. The engine already owns two in-file markers, `headwater:generated` and `headwater allow=`. A third marker in the same namespace takes no name from an adopter's own namespace. The name is read to its last name character, so write white space between the name and a comment closer such as `-->`.

**The region is the bytes between the two marker lines.** It starts after the newline of the line that opens it. It stops at the start of the line that closes it. So an edit to the comment syntax of a marker line does not move the digest. Regions with different names may nest or overlap.

**A region target that the file cannot satisfy is `relation.target.unresolved`, an error.** The message names the path and the region. These cases are refused:

- The file holds no region of that name.
- The region opens and never closes, or closes and never opens.
- The region opens twice, closes twice, or closes before it opens.
- The path part is a pattern with a wildcard. A region goes on a literal path only.
- The path part is a directory, or is not a regular file.
- The target is a list, and one member names a region. A list carries one digest over the union of the files of its members, which is a whole-file manifest. That digest would drop the region with no message. This limit opens again when an adopter asks for a list of regions.

**The digest covers the region alone.** The manifest has one line. The line is the path, `#` and the name. Then it holds a NUL byte, `sha256:`, the `sha256` digest of the region bytes and a newline. It is the same manifest form as the form for a whole file, with the region-qualified path as the path of the line. An edge onto a whole file keeps its manifest byte for byte, so no stamp in any corpus moves. The digest stays lazy. The resolver reads the file at bind, because whether the region is there and well formed decides whether the anchor resolves. It computes the digest only on first use.

**A region is a node apart from its file.** The identity of the anchor is `<path>#<name>`. So the edge onto region `a`, the edge onto region `b` and the edge onto the whole file are three nodes. Each has its own stamp, and each goes suspect on its own. Each pattern member of the graph carries the region beside the path part, and its pattern is the path part. So a query about the path matches each region edge on the file with no rule of its own. That is how `route`, the write-time hook, the `agent_rules` projection and change scope reach a region edge.

**A run with `--change` classifies a region edge over its region.** The classes `white_space` and `content`, and the rebuild of the prior digest, read the bytes of the region in the prior version and now. A prior version that holds no such region well formed is `content`. A control that spares `white_space` spares a white-space edit inside a region. That is also true when the same change edits content in another part of the file.

## Consequences

`headwater check` gets precision for a large governed file. A document that governs one function of `engine/crates/cli/src/main.rs` can govern a region around that function. Then an edit to another part of the file leaves that edge clean.

A region needs two marker lines in the governed file. The file then carries text that the engine reads. One sentence of [the evaluation of governs edges](../evaluations/governs-edges-what-an-anchor-reaches-what-covers-it-when-it-ages-and-where-a-session-meets-it.md) says "A governed file is opaque to the engine." That sentence stops holding for a region target, as it stopped holding for `comment-scan` under ruling 4 of [HW-DR-0073](0073-a-verification-is-a-kind-and-its-identity-is-minted-rather-than-found-in-the-code-that-cites-it.md). The evaluation is a record of one point in time, so this record does not edit it.

The write-time hook gets a path and no line numbers. So the hook still names each document that governs any region of the file. The precision arrives at `check`, which reads the bytes.

A region edge that a change makes suspect shows the path of its file under `touched by the change`, as a whole-file edge does. The finding names the region in the target that it quotes.

This record does not make `headwater explain` print the line span of a region, and it does not add a region to `headwater new --relates`. A separate issue can add both if an adopter asks for them.

The fixture `engine/crates/cli/tests/governs_region.rs` holds this decision. One case computes the stamp by hand from the manifest form. One pair of cases holds the two directions. An edit inside a region marks that region edge and the whole-file edge suspect. An edit outside every region marks only the whole-file edge. Further cases hold each refusal and the white-space classification.
