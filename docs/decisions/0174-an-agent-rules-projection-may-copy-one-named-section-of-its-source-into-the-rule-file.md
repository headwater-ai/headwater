---
id: HW-DR-0174
status: current
status_since: 2026-12-17
summary: "An agent_rules projection that states `copy_section` copies the section of each source under that heading after the pointer, with LF line ends. The copy counts against the budget. Relative links resolve from the rule file, and reference links become inline links. A source with no such section gets the pointer and a report line. The {dir}/AGENTS.md form refuses the member."
last_verified: 2026-12-17
title: "An agent_rules projection may copy one named section of its source into the rule file"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0115
    - HW-DR-0140
  governs:
    - engine/crates/generate/src/agent_rules.rs
  traces_to:
    - HW-IFACE-headwater-generate
    - HW-SPEC-ai-integration
---

# An agent_rules projection may copy one named section of its source into the rule file

## Context

[HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) states that the body of a rule file "is a pointer and not a copy". It holds the label, the summary and the path of the source, and the instruction to read the source. An agent receives the rule only when it opens the source.

An adopter measured the cost at engine 0.12.0 ([#2465](https://github.com/headwater-ai/headwater/issues/2465), adopter note R33). The projection wrote 32 rule files from 32 sources, 16,591 bytes in all. 5 of the adopter's 24 hand-written instruction files hold rule text that no generated file can carry, so the adopter keeps those files by hand.

The owner ruled on 2026-12-16: "R33-a (rule text in generated agent files). YES: a projection may copy one named section of the document, opt-in per projection, within the existing size budget. This amends HW-DR-0115."

## Decision

**The member is `copy_section`, and its value is the text of one heading.** It is a string on one projection, such as `copy_section: Requirements`. The engine takes it on an `agent_rules` alone and refuses it on every other kind. It refuses an empty value and a value that is not one string. A projection that states no `copy_section` writes the pointer body of HW-DR-0115, byte for byte.

**The section is found by heading text.** The emitter reads the headings that the census parsed, outside a block quote, in document order. The first heading whose text is the declared name opens the section. The text is what a reader sees: inline markup and an explicit `{#id}` are not part of it, and the match is exact. A `#` line inside a fence is code and not a heading.

**The section ends at the next heading at the same level or above, or at the end of the body.** A deeper heading stays inside the section. White space at the end of the section is removed.

**The copy stands between the pointer sentence and the last line.** One blank line comes before it and one after it. The copy is the source's own bytes, from the bytes that the census read and parsed, and not from a second read of the file. The copy changes the line ends, and the next paragraph states what it changes in the links. A CRLF line end in the source becomes LF, the line end of the rest of the rule file. Without that change, a CRLF source gives a file with two kinds of line end ([#2496](https://github.com/headwater-ai/headwater/issues/2496)).

**Relative links in the copy resolve from the rule file.** The emitter counts a relative destination from the directory of the source. It then writes the destination relative to the directory of the rule file, as it writes the pointer link. A destination that is a fragment alone becomes the path of the source and the fragment. A reference link becomes an inline link with the title of its definition, because its definition can be outside the section. This includes a reference link whose destination stays as the source wrote it. The emitter removes each reference definition that the parse reports inside the section, and a link does not have to use the definition. A definition that is alone on its lines goes with those lines, and the copy keeps one blank line where the definition stood between two. A definition that shares its line, such as one in a block quote, loses its own bytes alone. A second definition of one label goes with the first. A definition that stands after a list, and not inside one of its items, ends that list. Where the next line of text opens a list item or is indented, the copy holds the line `<!-- -->` in place of the definitions. That HTML comment holds nothing, and it keeps the list apart from the text after it, as the definition did. The comment stands at the indent of the definition, so a definition inside an item ends a list of that item alone. In a block quote, the comment stands after the marks of the quote. The emitter reads each list from the parse, and it reads two groups of definitions with blank lines between them as one group. The emitter does not keep one shape. A line of text can stand directly under a definition, with no blank line between them, indented by four columns or more. The engine reads that line as a paragraph in the source, and some other readers of Markdown read it there as code. In the copy the definition is gone, and the line is indented code for every reader. The emitter writes a title that runs over two lines on one line, without the `>` marks of a block quote. So a heading or a row of a table does not end inside the title. In a cell of a table, it writes a `|` of the title or of the destination as `\|`. A definition in the copy counts its path from the directory of the source. It also makes a link of each `[label]` in the other text of the file that holds the copy ([#2552](https://github.com/headwater-ai/headwater/issues/2552)). The emitter finds a destination with a backslash escape or a character reference, such as `c\_d.md`, as written. It rewrites it from the text that the parse reads. The emitter rewrites the `href` value of an HTML `<a>` tag in the same way, in an HTML block and in inline HTML. It does not rewrite one in a code span, a fence or a comment. An external destination, an absolute path, an autolink and a path above the top level of the repository stay as the source wrote them. When the emitter cannot rewrite a relative destination, the run names the source and the link as written on one report line. The run does not fail. An example is an `href` that holds a character reference. The remedy is a Markdown link with a plain destination.

**The copied bytes count against `per_file` and `aggregate`.** The budget reads the rendered file, and the copy is part of it. So the prune, `generate --check` and `projection.budget.exceeded` all read the section through one measurement. An edit inside the section changes the rendered file, so the committed rule file is stale under `--check`. When a rule is past `per_file` with a section, the report and the finding name the section as a layer to trim, beside the summary.

**A source with no section of the declared name gets the pointer body.** Its rule file is written and measured, and the run reports the source by its path. The run does not fail, because the file is written and no source is left without one.

**The Copilot form and the Claude Code form take the member. The `{dir}/AGENTS.md` form refuses it.** The first two write one file for each source. The per-directory form of [HW-DR-0140](0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) writes one list entry for each source in a directory. A section in each entry would put the text of several documents into one file. This narrows the owner's ruling, and the narrowing is reversible. The question opens again when an adopter asks for a copied section on the Codex form.

**Note of 2026-12-24 ([#2552](https://github.com/headwater-ai/headwater/issues/2552)).** The two paragraphs on the copy and its links changed in place. Before, a reference link whose destination stayed as written stayed a reference link. A reference link that became inline lost the title of its definition. A definition inside the section stayed in the rule file with the path that the source wrote. An image inside a reference link was left as written and named. Now the copy rewrites that image. Emitter set 3 is the raise, and [HW-DR-0181](0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md) records why the copy removes a definition and does not rewrite it.

## Consequences

A rule file that copies a section states a rule. The governing document still owns the rule, and the copy cannot drift from it, because `generate --check` fails on the next edit inside the section. An edit outside the section moves no byte of the rule file.

A copied section is usually longer than the pointer. In the Beacon fixture, the pointer rule is under 600 bytes, and the `Requirements` section of the API design standard alone is 670 bytes. So a projection that states `copy_section` usually needs a larger `per_file`. The package defaults of HW-DR-0115 do not change.

[HW-OBL-0277](../obligations/0277-the-session-driven-builds-of-late-november-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) item 20 records that `aggregate` measures bytes on disk and not the load of one edit. A copied section makes that gap larger, because each loaded rule file is larger. This record does not close the item.

The rest of the source is still not copied. A team that wants two sections in a rule file writes one section that holds both.
