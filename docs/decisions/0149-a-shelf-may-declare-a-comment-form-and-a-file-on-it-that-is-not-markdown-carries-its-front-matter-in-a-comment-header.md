---
id: HW-DR-0149
status: current
status_since: 2026-12-07
summary: "A shelf may declare `comment: hash` or `comment: double_dash`. A file on that shelf that is not Markdown is then a document, and a comment header at its top holds its front matter. A sidecar file was refused."
last_verified: 2026-12-07
title: "149 — A shelf may declare a comment form, and a file on it that is not Markdown carries its front matter in a comment header"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  constrains:
    - HW-DR-0029
  governs:
    - engine/crates/doc/src/comment.rs
    - engine/crates/census/src/census.rs
    - engine/crates/census/src/shelves.rs
    - engine/crates/meta/meta-schema.yml
    - engine/crates/scaffold/src/fix.rs
---

# 149 — A shelf may declare a comment form, and a file on it that is not Markdown carries its front matter in a comment header

## Context

[#2106](https://github.com/headwater-ai/headwater/issues/2106) reported that only a Markdown file can be a document. The census gave the outcome `not a document` to every file whose name does not end in `.md`, except a marked projection output. An adopter had about 150 such files that they wanted to govern: 80 scenario files, 37 SQL drafts and 32 run files. None of them could hold a status or be the source of an edge.

[HW-DR-0029](0029-q29-whether-a-corpus-root-may-contain-code-and-what-an-interface-contract-may-reach.md) holds that a path is corpus content only where a file with no front matter is a defect. Under that test, a code file was never corpus content, because nothing let it carry front matter.

The owner ruled on #2106 on 2026-12-07 (UTC): "Comment header per folder". A file that is not Markdown carries its kind, its status and its relations in a comment block at the top of the file. The comment form is the one that its folder declares. The owner refused a sidecar file.

## Decision

**A shelf may declare a comment form.** The member is `comment`, and its values are `hash` and `double_dash`. The meta-schema adds the member, and it is optional. A file that is not Markdown, on a shelf that declares a form, carries its front matter in a comment header in that form:

    # ---
    # id: ACME-SC-0001
    # status: draft
    # relations:
    #   traces_to: [ACME-REQ-0004]
    # ---
    Feature: login

**The header form is the `---` block with the prefix in front.** The opening fence is the first line of the file, after an optional byte order mark. It is the prefix, one space and `---`. The closing fence has the same form. Each line between the two fences is the prefix alone, or the prefix, one space and YAML. Any other line before the closing fence is a broken header, and the census gives the file the outcome `unreadable`. A file that does not open with a fence has no front matter, and the census gives it the outcome `untyped` on its shelf. The remedy that the census writes for that file names a header in the shelf's form, and never a `---` block.

**One `#!` line may come before a `hash` header.** A shell script cannot move its interpreter line. No other form has such a line, so a `double_dash` header must be on the first line.

**The body is empty.** The text after the closing fence is code and not Markdown. A Markdown scan of it would read each `#` comment line as a heading. So no section, link, language or voice rule reads the code. The body digest is taken over the bytes after the header, so a digest that tracks the document also tracks the code.

**The census step for a file that is not Markdown has three parts, in this order.** A file in a format that a projection writes, which carries the marker, is `generated`. A file that the one shelf with the highest specificity claims, where that shelf declares a comment form, is read in that form. It then goes through the remaining steps as any document does. Every other file that is not Markdown is `not a document`, and that includes a file that two shelves claim equally. A Markdown file on a comment shelf keeps its `---` block.

**The values are names and not the comment characters.** In YAML, an unquoted `#` starts a comment, so `comment: #` loads as no value. An adopter would write that line, and validation would accept it as a shelf with no comment form. A named value has no such trap.

**`//` waits.** No file type of the adopter trial uses it. Add the value `double_slash` when an adopter names a file type that needs it. It costs one value in the meta-schema, one arm of `CommentStyle` and one test case.

**The sidecar was refused.** A sidecar keeps the front matter of a code file in a second file beside it. #2106 requires that the metadata lives with the document. A sidecar separates the two, so a move or a delete of one file leaves the other orphaned. A sidecar also doubles the census rows of every governed code file.

**This record narrows HW-DR-0029 and does not replace it.** HW-DR-0029's test stays: a path is corpus content only where a file with no front matter is a defect. A comment shelf extends that test to the files on it that are not Markdown. On such a shelf, a missing header is a defect that the census reports. Every other file that is not Markdown, under the root, keeps the outcome `not a document`.

## Consequences

The decisive fixture is `engine/crates/cli/tests/comment_header.rs`. In it, a Gherkin file and an SQL file on two comment shelves each hold a status and a `traces_to` edge. `explain` shows the edge at both ends, and `check --strict` reports nothing about either file. With the `comment` line removed, the Gherkin file is `not a document` and holds no edge. A status outside the lifecycle is reported at its line and column in the header.

The YAML loader reads the header after the prefix and its space become the same number of spaces. So the loader reads a root mapping indented by two or three columns, and every span that it reports is already a file coordinate. The `Origin` of the loader needs no column correction. The unit cases in `engine/crates/doc/src/comment.rs` hold this for both forms.

`headwater check --fix` refuses a text patch to a file that is not Markdown and that opens with no `---` block. A facet patch already refused such a file. So the fixer never writes into a code file.

A link to a file with a comment header resolves by its path, as before. Such a file has no Markdown headings, so `link.fragment.unresolved` gives no verdict on a fragment into it. A line link such as `login.feature#L3` is thus not a finding.

Four parts of the work are not done:

- The state transition check over git history reads a prior version only of a `.md` path. So it does not check a status change in a comment document.
- `taxonomy validate` does not refuse a comment shelf whose kind requires sections. A document on that shelf has no Markdown body, so each required section is reported missing on each file.
- `headwater new` cannot write a comment header.
- The `double_slash` form waits for an adopter, as above.
