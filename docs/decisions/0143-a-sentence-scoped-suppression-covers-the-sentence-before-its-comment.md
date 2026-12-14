---
id: HW-DR-0143
status: current
status_since: 2026-12-08
summary: "A `scope=sentence` directive covers the last sentence of its block that starts before the comment. The comment's place is the anchor, so the directive moves with its sentence, and a sentence index or a quoted fragment was rejected."
last_verified: 2026-12-08
title: "143 — A sentence-scoped suppression covers the sentence before its comment"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-OBL-0278
  governs:
    - engine/crates/check/src/suppression.rs
---

# 143 — A sentence-scoped suppression covers the sentence before its comment

## Context

[#2107](https://github.com/headwater-ai/headwater/issues/2107) came from an adopter trial. A suppression directive had two scopes, `file` and `block`. A paragraph is one source line in a corpus that does not hard-wrap, so a block is the whole paragraph. No scope was narrower than that.

The voice rule flags a sentence such as "An item that no longer holds must be withdrawn." The words `no longer` are a `change_narration` pattern, but the sentence states a rule and narrates no change. Before this decision, the only directive that released that one finding also exempted every other sentence of its paragraph or its file. Each of those sentences then went unchecked for the rule until the directive expired.

The issue asked for a scope that covers one sentence. The open question was how a directive names its sentence. [The check layer](../spec/check-layer.md) holds sentence segmentation in the parser and not in a rule, and the parser already gives each sentence a span. An inline comment inside a paragraph is a code run with a span of its own. The splitter starts a new sentence at a code run that follows a sentence end.

[HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) records engine choices that only contract prose states, with no decision record behind them. This decision keeps the anchor rule from becoming one more case of that obligation.

## Decision

`scope` takes a third value, `sentence`. The directive keeps its four keys and their rules: `allow`, `scope`, `until` and `reason`, with `note` optional.

A `scope=sentence` directive covers the last sentence of its own block that starts before the comment does. An author writes the comment directly after the sentence it exempts:

- In `S1. <!-- … --> S2.`, the directive covers S1. The span of S2 starts at the comment, so S2 stays checked.
- In `S1. S2. <!-- … -->` at the end of a block, the directive covers S2.
- A comment written inside a sentence covers that sentence.
- In `S1.<!-- … --> S2.`, with no space after the period, the splitter does not split. The directive covers the merged sentence.
- A comment that opens its block, or a comment that stands alone as a block, has no sentence before it in its block. The engine refuses that directive, and the inventory reports the refusal. A sentence in an earlier block does not count.

A finding is covered when its line and column fall inside the span of the sentence. A finding with line 0 is about the document and not about a place in it, so a sentence directive never covers it. A block directive has the same limit.

The engine segments sentences only for a document that holds a directive whose `scope` field is `sentence`, and it does that once for the document.

A sentence directive is counted with the other directives, in the counts that the report already prints. It adds no count of its own. Suppression runs after outcomes are cached, so no rule changes its behavior, and no rule version moves.

Two other ways to name the sentence were rejected:

- **A sentence index, such as `sentence=3`.** The index changes each time a sentence above it is added or removed. The directive then covers a different sentence, and nothing reports the move.
- **A quoted fragment, such as `match="…"`.** It needs a fifth key outside the grammar. A one-word edit to the sentence breaks the match, and the directive then becomes `unused`. The comment's place gives the same `unused` result when the rule stops matching, and it needs no new key.

## Consequences

The comment's place in the text is the anchor, so the directive moves with its sentence when other sentences are added, removed or reordered. When an author rewords the sentence until the rule stops matching it, the directive becomes `unused`, and the report names it. When an author splits the sentence, the directive covers the part directly before the comment.

A sentence-scoped directive narrows *where* a directive reaches and not *which part* of a rule it releases. One directive on the voice rule still releases every category of that rule in its sentence.

[headwater check](../interfaces/headwater-check.md) states the grammar of a directive and the reach of each scope. The help page of the verb, [the assurance model](../spec/assurance-model.md#suppression) and the [glossary](../spec/glossary.md) state the same three scopes.

CommonMark reads a paragraph or a list item whose line opens with a comment as raw HTML. The engine then does not read that comment as a directive, and it reports nothing for it. The opening position therefore occurs only in a heading or a table cell, and the trailing position is the one to use.
