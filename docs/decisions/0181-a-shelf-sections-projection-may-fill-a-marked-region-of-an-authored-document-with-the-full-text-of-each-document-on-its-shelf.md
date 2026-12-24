---
id: HW-DR-0181
status: current
status_since: 2026-12-19
summary: "A shelf_sections that states `region` fills a marked region of an authored file. Each entry is a heading, the pointer line and the whole body of a shelf document. The rest of the file stays authored, and check reads the source and not the copy."
last_verified: 2026-12-19
title: "A shelf sections projection may fill a marked region of an authored document with the full text of each document on its shelf"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0174
    - HW-DR-0177
  governs:
    - engine/crates/generate/src/shelf_sections.rs
    - engine/crates/generate/src/copy.rs
  traces_to:
    - HW-IFACE-headwater-generate
    - HW-DR-0126
    - HW-DR-0137
---

# A shelf sections projection may fill a marked region of an authored document with the full text of each document on its shelf

## Context

An adopter keeps a specification as one requirement per document, 802 entries in 54 documents. A reader wants to read a part of that specification as one page. Before this record, no projection could write into a file that a person wrote. A `shelf_sections` file is a whole file that the engine owns, and under each heading it holds one pointer line. `headwater generate` refuses an output path that holds a file with no generated-file marker.

The owner ruled on [#2370](https://github.com/headwater-ai/headwater/issues/2370) on 2026-12-14. A projection may fill a marked region of an authored document and keep it current, and the rest of the file stays authored. The region holds the full text of each document under its heading, and not the link and the summary alone. The output is generated Markdown that `generate --check` holds. It is not rendering, so it stays inside [vision and scope](../spec/vision-and-scope.md). The clauses on link rewriting, heading demotion and anchor collision apply.

Two records made the change smaller. [HW-DR-0126](0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md) defines the `headwater:region` and `headwater:endregion` markers and their reader. [HW-DR-0174](0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md) built the copy of a source section and the rewrite of its links.

## Decision

**The declaration is a member, `region: <name>`, taken on a `shelf_sections` alone.** It is not a new kind. A member follows the precedent of `copy_section` (HW-DR-0174) and `show` ([HW-DR-0180](0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md)): a member taken on one kind changes what that kind writes. A new kind would change the count of declarable kinds that [engine architecture](../spec/engine-architecture.md) states. A `shelf_sections` with no `region` writes the bytes it wrote before. The choice is reversible: a later meta-schema minor version can make the member a kind of its own and keep the member as an alias. Two things open the choice again. The first is a second kind that asks for region output, such as a `relation_view` into a region. The second is an owner request for a region that holds links only, which separates a region from full text. Under the second, add `copy: body|pointer`, with `body` as the default under `region`.

**The declaration names one shelf and an authored Markdown file.** The engine refuses `region` on any other kind. It refuses it with an `output` that holds `{shelf}`, with no shelf or more than one shelf in `for`, with `identity`, and with `committed: false`. It refuses a name that the marker grammar of HW-DR-0126 does not read, and an `output` that is not `.md` or `.markdown`. It refuses two entries on one region of one file.

**The engine owns the bytes between the two marker lines, and nothing else.** The marker lines are not part of the region, as HW-DR-0126 states. `generate` cuts the region out of the file, compares it, and writes the new bytes between the marker lines. It leaves every other byte as it is. The region takes the line end of its opening marker line: CRLF where that line ends in CRLF, and LF in every other case. The comparison uses the same line end. An edit outside the region is never stale. The engine refuses a file that is absent and a file that carries the generated-file marker. It refuses a region that is missing, opens twice, closes twice or closes before it opens. The refusal names the declaration and the reason, fails `generate` and `--check`, and stops every write of the run.

**An entry is a heading, the pointer line, and the whole body of the document.** The heading is the value of the facet in the `name` role, one level below the nearest heading above the opening marker. The pointer line is the one that a `shelf_sections` file writes. The body is every byte after the front matter, a leading title heading included. Its headings move so that the highest of them is one level below the entry heading. Relative links are rewritten by the code of HW-DR-0174, from the directory of the authored file. A link to a heading of the source becomes a link to that heading in the source. So no link in a copy points at a copy. Each reference link becomes an inline link, and each reference definition of a body stays with its destination rewritten, as HW-DR-0174 states. The emitter declines the whole region in four cases. A heading would pass level 6, or two entries share a name. An entry name is the text of a heading outside the region, or a body holds a region marker.

**The leading title heading is copied, and that choice is reversible.** The alternative drops a leading heading whose text equals the name facet. The question opens again when an adopter reports that a title heading that repeats in the output is a defect.

**`headwater check` reads the source and not the copy.** No document rule reads the lines of a region that a declaration names, and no directive there is read. This narrows [HW-DR-0177](0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md) inside a classified document. Without it, each defect in a source is reported twice, and a copied `scope=file` directive suppresses findings in the authored prose. `check --fix` writes nothing in such a region, so a fix never makes the region stale. The set of regions comes from the declarations and not from the markers. So a `headwater:region` that no declaration names stays prose that every rule reads. Findings in the copy are dropped with no count, as for a generated file. The alternative counts them in the coverage summary. The question opens again when an adopter reports a defect that the copy hid and the source did not show.

**No region entry gets an identity of its own.** [HW-DR-0137](0137-a-register-entry-is-one-document-headwater-split-turns-a-table-into-documents-and-an-addressable-row-or-block-is-not-built.md) rules that an entry is one document, and the region is a projection of those documents.

**Note of 2026-12-24 ([#2552](https://github.com/headwater-ai/headwater/issues/2552)).** The two paragraphs above gained two rules, and emitter set 3 is the raise for both. First, the region takes the line end of its opening marker line. Before, the engine wrote LF into every file, so a CRLF file held two kinds of line end after one write. The rule reads one line and counts nothing, and it keeps a CRLF file CRLF. A file with two kinds of line end keeps both outside the region, because the engine does not own those lines. Second, each reference link of a body is an inline link in the region. Each reference definition stays where the source wrote it, with its destination rewritten. Before, a definition kept a path that counts from the directory of the source. A reference link whose destination stayed as written still read its definition. A region holds many bodies, and two bodies can define one label, such as `[1]`, with two destinations. Markdown reads the first definition. So such a link of the second body pointed at the destination of the first, and no check reported it. An inline link reads no definition.

**A copy without its definitions was built and withdrawn.** The first build of this change removed each reference definition from a copy. Three verifies of pull request #2678 measured that choice. A reference definition is a block. It ends a list, it parts two blocks of indented code, and it can be the first content of a list item. Without the definition, its neighbors meet. The second and third verifies found 13 shapes in which the copy had a different block structure from its source. `generate` reported none of them. The build wrote an empty HTML comment in place of a definition that ended a list. Each verify found a pair of neighbors that the rule did not read. None of the 13 shapes can occur where the definition stays. So a copy removes no definition, and the engine writes no line of its own into a copy. A line of the engine's own inside a copied body needs a ruling of the owner on the issue.

**One limit stays, and it is not new.** A definition in a copy defines its label for the whole file that holds the copy. So a `[label]` that the author or another body wrote as plain text becomes a link there. Where the region stands above the author's own definition of the same label, the definition of the copy wins. Versions 0.16.0 and 0.17.0 do the same, and after this change the destination resolves. The engine renames no label and removes no definition to close this limit. The question opens again when an adopter reports that a label of a copy met a label of the authored file.

## Consequences

An adopter can split a specification into one document per requirement and still read a part of it as one page. `generate --check` holds the page to its sources. The emitter set did not change when the region arrived, so no corpus that declared no region got new bytes then. Emitter set 3 is a later raise, and the note of 2026-12-24 above records it.

A committed region over a shelf whose files take consecutive numbers is a stored list. Two branches that each add a document change the same lines, and the merge conflicts, as [HW-DR-0154](0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) describes. The merge driver of this repository cannot regenerate a file that a person also wrote. An adopter accepts that cost when they declare a region. It is not a refusal.

The copy code of HW-DR-0174 now has two callers, so a change to how a link is rewritten changes both outputs.
