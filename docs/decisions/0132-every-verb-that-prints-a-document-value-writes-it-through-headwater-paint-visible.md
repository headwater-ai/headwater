---
id: HW-DR-0132
status: current
status_since: 2026-12-07
summary: "Every verb that prints a value from a document as prose writes it through `headwater_paint::visible`. A control character is an instruction to a terminal or a CI log. `check` did so from #1970, and `explain`, `route`, `show` and `generate` did so from #2069."
last_verified: 2026-12-07
title: "132 — Every verb that prints a document value writes it through headwater_paint::visible"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/paint/src/lib.rs
  traces_to:
    - HW-IFACE-headwater-check
    - HW-IFACE-headwater-explain
    - HW-IFACE-headwater-route
    - HW-IFACE-headwater-show
    - HW-IFACE-headwater-generate
---

# 132 — Every verb that prints a document value writes it through headwater_paint::visible

## Context

A file name, an identifier, a title and every other value that a document supplies can hold a control character. The engine prints these values to a terminal, to a CI log and into a Markdown table. Each of those readers acts on a control character. An escape sequence recolors or clears a terminal. A line feed opens a new line, and GitHub Actions reads a line that opens with `::` as a workflow command.

[#1970](https://github.com/headwater-ai/headwater/issues/1970) found that `headwater check` printed such values raw. PR [#2065](https://github.com/headwater-ai/headwater/pull/2065) (`8c7d15c7b`, 2026-11-24) made the four formats of `check` write each control character as visible text. PR [#2074](https://github.com/headwater-ai/headwater/pull/2074) (`281f369a9`, 2026-11-24) did the same for the graph section of the text report. [#2069](https://github.com/headwater-ai/headwater/issues/2069) then found the same defect in the other verbs, and PR [#2129](https://github.com/headwater-ai/headwater/pull/2129) (`bfb180f22`, 2026-11-26) closed it for `explain`, `route`, `show` and `generate`.

The interface contracts of those five verbs state the behavior. [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) found that no record held the reason, as its item 2.

## Decision

**Every verb that prints a value from a document as prose writes it through `headwater_paint::visible`.** The function is in `engine/crates/paint/src/lib.rs`, and its doc comment is the first statement of these reasons. This record holds them where a reader of the decisions shelf finds them.

- **The set is every character that `char::is_control` names: C0, DEL and C1.** C1 is in the set because U+009B is a control sequence introducer on some terminals. A line feed is in the set, because a value never carries a legitimate line break. A tab is in the set, because it moves a column.
- **The form is a visible backslash form.** `\n`, `\r` and `\t` keep their usual names. Every other control character is written `\xHH`. Every control character is below U+00A0, so two hex digits are always sufficient.
- **A value that opens with `::` has its first colon written `\x3a`.** A renderer prints a path at the start of a line. Such a line is a workflow command, whether or not it holds a control character.
- **A backslash is not escaped.** So a clean path is written back unchanged, and the function borrows it with no copy. The cost is one ambiguity: a name that holds `\` and then `n` reads the same as a name that holds a line feed.
- **JSON and SARIF give the exact value.** They escape with the string syntax of JSON, so a parser gets back the exact bytes. A reader who must tell the two names above apart reads one of those formats.

One function holds the rule for every verb. A new verb that prints a document value calls it, and it does not write a second copy of the set.

## Consequences

The contracts of [headwater check](../interfaces/headwater-check.md), [headwater explain](../interfaces/headwater-explain.md), [headwater route](../interfaces/headwater-route.md), [headwater show](../interfaces/headwater-show.md) and [headwater generate](../interfaces/headwater-generate.md) each state this behavior. This record gives the reason for those sentences.

A verb that prints a document value and does not call `visible` breaches this record. No check finds that breach. The test suites of each verb hold their own output, so a breach shows only where a test plants a control character.

[HW-OBL-0180](../obligations/0180-a-renderer-s-color-mode-is-wired-at-a-call-site-that-no-type-forbids-from-being-wrong.md) also governs `engine/crates/paint/src/lib.rs`, for how each verb selects its color mode. This record does not change that obligation.

**What reopens this record.** A reader outside this repository who needs the exact value in a prose format reopens the choice to leave a backslash unescaped.
