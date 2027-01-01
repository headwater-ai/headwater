---
id: HW-DR-0208
status: current
status_since: 2027-01-01
summary: "A word such as `on` or `where` is never the only reason that `route` offers a document whose kind is under an English tag. The engine holds the closed list. A term count cannot do this, because in a corpus of two documents `on` and `api` have the same counts. The list changes what is offered and never the order."
last_verified: 2027-01-01
title: "Route reads a built-in list of English function words for a document under an English language regime"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the adjudication and the measurements of #2984"
relations:
  traces_to:
    - HW-DR-0071
    - HW-DR-0203
    - HW-DR-0206
  governs:
    - engine/crates/query/src/route.rs
---

# Route reads a built-in list of English function words for a document under an English language regime

## Context

`headwater route` offers a document only where a term of the task separates it from the other documents. A term separated where at most half of the documents carry it. The comment in the code said that this rule keeps the word `the` out of a ranking with no word list for one language. [HW-DR-0071](0071-a-route-offers-a-document-and-never-a-heading-inside-it.md) repeats that reason.

[#2984](https://github.com/headwater-ai/headwater/issues/2984) shows where the rule fails. A corpus held two specifications, and the summary of one was "The API puts requests on a queue." The task `change where invoices are stored on disk` received that document, and the only term that matched was `on`. In a corpus of one document, each term separated, so the same task received the same document.

**A larger corpus does not repair this.** A summary is one sentence, so most function words are in fewer than half of the summaries at any size. The adjudication routed the 361 graded prompts of `tools/run/relevance-grade/sample.tsv` against this repository, which holds 744 classified documents. Of the 1,421 ranked pointers, 575 rested on function words alone. The grades call 11 of the 1,421 pointers correct, and none of the 11 rested on function words alone.

No owner ruling covers this question. The adjudicator of #2984 made the ruling below.

## Decision

**The engine holds one closed list of English function words.** It is `FUNCTION_WORDS` in `engine/crates/query/src/route.rs`. The list holds articles and other determiners, pronouns, prepositions, conjunctions, auxiliary and modal verbs, and interrogatives. It also holds `no`, `not`, `also`, `then`, and the stubs that a contraction leaves, such as `don` and `ll`.

**A word with a common technical reading is not in the list.** Examples are `us`, `up`, `down`, `off`, `go`, `id`, `like`, `use` and `done`. A word that is absent by mistake costs one guessed pointer. A word that is present by mistake hides a document, so a doubtful word stays out.

**`route` reads the list only for a document whose kind is under an English language regime.** The primary subtag of the tag decides, so `en`, `en-US` and `en-GB` all count. `headwater/standard` puts `en-US` on each governed document ([HW-DR-0203](0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md)). An adopter thus gets the correction with the engine and moves no pin. The language rule reads its built-in spelling table on the same terms, under `en-US` alone ([HW-DR-0206](0206-british-spelling-is-the-tag-en-gb-it-reports-no-american-form-by-itself-and-a-required-heading-is-not-read-for-its-words.md)).

**The list decides which documents `route` offers, and it does not change a score.** A function word is never the only reason to offer a document, and the evidence of a pointer does not name it. Its weight is the count of the documents that do not carry it, as for each other term. So the list does not change the order of the offered documents.

The anchor step, the identifier step, the name step and the purpose step do not read the list. The words `why` and `what` are the signal that the purpose step uses.

**Five other designs were rejected:**

- **A list in the package.** It needs a new member of the language regime, a package version and an engine floor. No adopter gets the correction before they move the pin.
- **A count over the document bodies.** `route` stops at the end of the front matter, and HW-DR-0071 keeps the body out of what it reads.
- **The words of the `answers` and `intent` text of the purposes.** The standard package holds `on` there, and it does not hold `in`, `to` or `where`. It also holds `component` and `system`, which are content words.
- **A count with a different threshold.** In a corpus of two documents, `on` and `api` have the same counts, and `api` must still reach its document.
- **The list for each document, with no test of the tag.** A word of this list can be a content word in another language.

## Consequences

- A task that matches a purpose, and that shares only function words with an English corpus, gets the silence `no_document_reached`. A task that matches no purpose gets `no_purpose_matched`, because that gate comes first.
- A document under no language regime, or under the tag of another language, routes by the count alone. In this repository, the kinds that the overlay puts under no regime still receive pointers on function words alone.
- The `distinctive` member of the JSON document lists a function word only where the corpus holds a document under no English language regime. That document does not have to hold the word, so a listed word can offer nothing. A content word is listed on the same terms. The `terms` member and the shape of the JSON document do not change.
- An English adverb, such as `again`, can still offer a document by itself.
- **The question opens again when a corpus under another language, or one that needs its own words, asks for a list.** The list then becomes a member of the language regime, as `spellings` is.
