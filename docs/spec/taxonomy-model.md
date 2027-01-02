---
id: HW-SPEC-taxonomy-model
status: current
status_since: 2026-08-01
last_verified: 2026-12-18
summary: The central design, which declares kinds, facets, relations, regimes, the immutable core, and customization by overlay.
doc_type: design_spec
title: "The taxonomy model"
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: [claude-fable-5, claude-opus-5]
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  builds_on: [HW-SPEC-conceptual-model]
  governs:
    - engine/crates/check/src/self_target.rs
  cites_evidence:
    - HW-EVAL-adjacent-work
    - HW-EVAL-default-taxonomy-first-run
    - HW-EVAL-graph-export-and-federation
    - HW-EVAL-relation-storage
    - HW-EVAL-schema-format-walkthrough
    - HW-EVAL-the-serving-boundary
    - HW-EVAL-theoretical-foundations
    - HW-EVAL-warrant-and-adjudication
    - HW-EVAL-what-a-check-can-know
---

# The taxonomy model

**This is the central design of the system.** Everything else is downstream of it.

> **Revision note.** This document contains five structural changes that [the theoretical-foundations evaluation](../evaluations/theoretical-foundations.md) proposed. The changes are: nuclearity on relations, windowed participation expectations, an immutable semantic core, versioning by measured compatibility, and purpose as an explicit declaration. Reading precedence is derived from nuclearity, succession, and the governance family. Relation families arrived as a dependency of the precedence change. The [core-concepts review](../reviews/README.md) later cut the per-relation `dominance` declaration, which was redundant wherever nuclearity or succession already determined the order. The review also called it unused elsewhere. The [schema-format walkthrough](../evaluations/schema-format-walkthrough.md) found that governance was unanswered rather than unused, and the derivation now carries a clause for it. That walkthrough made four further changes here. Endpoints are the only declaration of a permitted relation, abstract kinds have semantics, compatibility gained an `addressability` dimension, and the migration payload rewrites overlays. The [first-run walkthrough](../evaluations/default-taxonomy-first-run.md) then made three more, all in what the default taxonomy enables. The base enables `governs`, no base relation is `created_by: author`, and optional content ships as add-only bundles.

## The problem being solved

In the systems that this replaces, the taxonomy exists in at least three places at once. It exists as prose in a standards document, as constants in each linter, and as path globs in the AI instruction files. Those three copies drift. Worse, the third copy is *executable*.

A customer whose documentation culture differs must thus fork the tooling to express the difference. The difference can be different shelf names, an extra document kind, or a lifecycle with an extra state. That customer then cannot take upstream fixes.

The taxonomy must thus be:

- **declarative** — data, not code.
- **complete** — nothing structural known only to the engine.
- **validated** — the schema itself has a schema.
- **composable** — customization by overlay, never by fork.
- **versioned** — a change is a release, with a migration path.
- **explainable** — the engine can justify every classification decision.

## Shape

A taxonomy is one logical document. The engine assembles it from a base package plus zero or more overlays, and it resolves to a single validated object. The form below is YAML, for illustration. [Q2](decisions.md#q2--schema-format) made that the binding decision.

```yaml
taxonomy: acme-engineering
version: 3.2.0
extends: headwater/standard@2.1.0        # base package, or null for from-scratch; unread today, Q40

vocabularies:                          # authoring sugar: named value sets facets reference
  lifecycle_state:
    - {value: draft,      role: initial}
    - {value: current,    role: live}
    - {value: superseded, role: terminal-retained}
    - {value: deprecated, role: terminal-retained}
  audience: [engineer, operator, integrator, auditor]

purposes:                              # reader intents the corpus serves
  rationale:
    intent: explain why a choice was made and what it forecloses
    answers: ["why is it this way", "what was rejected", "what does this constrain"]
  behavior:
    intent: state what the system does, as it is now
    answers: ["what does this component do", "what may I rely on"]
  procedure:
    intent: enable a reader to carry out a task correctly
    answers: ["how do I do this", "what do I do when X happens"]

facets:
  status:
    role: state                        # engine-significant role
    values: $vocabularies.lifecycle_state
    required: true
  status_since:
    role: state_entered                # stamped on transition; the origin windows are measured from
    type: date
    required: true
  last_verified:
    role: freshness
    type: date
    stale_after_days: 180
  summary:
    role: scent                        # what routing and indexes surface
    type: string
    required: true
  owner:
    type: string
    required: false
  service:
    type: string
    volatility: stable
    value_from: root                   # the identifier of the corpus root, stated by no document
  audience:
    values: $vocabularies.audience
    required: false
    severity: warn

regimes:
  voice:
    declarative:
      forbid: [future_intent, change_narration, phased_rollout]
    narrative: {}
  lifecycle:
    standard:
      initial: draft
      transitions:
        draft:      [current, deprecated]
        current:    [superseded, deprecated]
        superseded: []
      retain_terminal: true            # a change that deletes one of them is refused
  language:
    default:
      tag: en-US                       # BCP 47: language and variant in one tag
      controlled: ste-house            # none | ste-house | ste-strict
      retired_terms:                   # a term this corpus no longer uses
        - term: reference system
          reason: the design stands on its own, and the attribution added risk
        # replacement is optional; with one, the fix is mechanical
        - term: docgov
          replacement: Headwater
          reason: the name was settled in Q10

relations:
  supersedes:
    family: succession
    from: [decision]
    to:   [decision]
    inverse: superseded_by
    reciprocal: required
    nuclearity: multinuclear           # both ends stand alone
    on_target: {set_state: superseded}
    lifecycle_sensitive: true          # its ends have a lifecycle
    created_by: scaffold               # who pays for this edge

  derives_from:
    family: derivation
    from: [agent_rule]
    to:   [standard]
    nuclearity: nucleus-satellite
    nucleus: to                        # the standard is the nucleus
    inherits: [status, last_verified]  # the satellite tracks its nucleus
    created_by: generator

  governs:
    family: governance
    from: [standard, specification]
    to:   [code_path]                  # an external anchor kind
    cardinality: many
    created_by: author

  conflicts_with:
    family: association
    from: [decision]
    to:   [decision]
    reciprocal: symmetric
    nuclearity: multinuclear
    invalid_when: {both: {status: current}}   # two live conflicting decisions

  implemented_by:
    family: evidence
    from: [decision]
    to:   [specification]
    created_by: hook                   # proposed at review time from the change

anchors:                               # non-document node types relations may target
  code_path:     {resolver: source-tree}
  ado_work_item: {resolver: ado-snapshot}   # reads a committed pin, never a live service

shelves:
  decisions:
    path: docs/decisions/{domain}/**   # the folder under decisions/ is the domain
    homogeneous: true
    kind: decision
    overridable: []                    # every binding is strict; name a bound facet to let a stated value override the folder
  specifications:
    path: docs/specifications/**
    homogeneous: true
    kind: specification
    layout: "{domain}/{component}/{aspect}.md"
  scenarios:
    path: docs/scenarios/**
    homogeneous: true
    kind: scenario
    comment: hash                      # a file that is not Markdown carries its front matter in a `# ---` header
  governance:
    path: docs/governance/**
    homogeneous: false
    discriminator: doc_type            # facet naming the kind
    kinds: [standard, methodology, runbook, reference, register, values]
    default_kind: standard             # the kind of a document that states no doc_type

kinds:
  decision:
    purpose: rationale                 # required; a kind without one is invalid
    write_when: a choice between alternatives was made, and a later reader would otherwise undo it
    identifier: {scheme: decision_id}
    voice: declarative
    lifecycle: standard
    facets:
      require: [status, status_since, last_verified, domain, summary]
      forbid:  [doc_type]              # placement already states the kind
    sections:
      require: [Context, Decision, Consequences]
      optional: [Alternatives considered, Related]
    relations:                         # what a decision may link to is derived from relation endpoints
      expect:                          # windowed participation: finds what should exist and does not
        - id: decision-realized
          relation: implemented_by
          to_kind: specification
          when: {status: current}
          within: 90d
          since: state_entered         # window origin: the state-entry date facet
          severity: warn
          rationale: a decision nothing implements is either not a decision or not done

identifier_schemes:
  decision_id:
    pattern: "{namespace}-DR-{seq:04d}"  # the namespace opens the identifier
    allocation: reconcile-first        # never reuse; scan before minting
                                       # no namespace here: a package cannot name one

core:                                  # what overlays may never remove or redefine
  requires:
    - facet_role: state
    - facet_role: freshness
    - facet_role: scent
    - purpose: rationale               # some kind must serve it
    - purpose: behavior
    - relation_family: succession
      lifecycle_sensitive: true
    - identifier_scheme: decision_id   # rewrite the pattern at will, never remove the scheme

projections:
  - kind: shelf_index
    for: [decisions, governance]
    output: "{shelf}/README.md"
    # show: [bound_facets, identifier, state]   # optional; headings per bound folder, `ID — name`, non-live states (HW-DR-0180), only a shelf_index takes it
  - kind: shelf_sections
    for: [decisions]
    output: docs/decisions/register.md
    # region: decisions              # optional; fills that marked region of an authored file with each document's body (HW-DR-0181), only a shelf_sections over one shelf takes it
  - kind: agent_rules                # one pointer file per document that governs code (HW-DR-0115)
    for: [decisions]
    output: ".github/instructions/{name}.instructions.md"
    budget: {per_file: 600, aggregate: 8192}   # bytes; only an agent_rules takes it
    copy_section: Requirements       # optional; copies that section of each source (HW-DR-0174), only an agent_rules takes it
    harness: [copilot-cli]           # optional; the agent tools it is for (HW-DR-0202), only an agent_rules takes it
  - kind: site_nav
    output: .headwater/nav.yml
  - kind: graph_export                 # a projection that leaves the repository
    profile: partner                   # the audience it serves
    format: json
    output: .headwater/export/partner.json
    filter: {exclude: {confidentiality: [internal, secret]}}
    tombstone: counted                 # counted | sealed
    committed: false                   # built at publish time by `headwater export`, never in the tree; a shelf_index and a site_nav take it too
  - kind: transcription                # requirement text copied from a pinned snapshot
    from: {anchor: ado_work_item}      # the resolver that owns the pin
    output: docs/requirements/
```

**A taxonomy source states its base package once, at `extends`, and the engine reads nothing from it today.** The meta-schema requires the key to validate as a package reference or `null`, and validation stops there. What composes a corpus's taxonomy is the consumer declaration of [distribution and federation](distribution-and-federation.md#consuming) instead. It selects one package by name and version, and layers bundles and an overlay onto it. `extends` at a taxonomy source's own root plays no part in that selection. Nothing compares the value a publisher wrote there against the package the source actually sits under. [Q40](decisions.md#q40--whether-extends-bundle-requires-and-an-overlays-taxonomy-key-are-a-mechanism-or-a-label) rules the key a label today. A publisher states the base they wrote against, truthfully, and no comparison follows from it.

## The thirteen declarations

| Declaration | Answers |
|---|---|
| `purposes` | What reader intents the corpus serves |
| `facets` | What metadata documents carry, its shape, and how hard it is enforced |
| `regimes` | Reusable rule bundles: voice, lifecycle, and language |
| `relations` | What typed links exist, their family, endpoints, nuclearity, and reciprocity |
| `anchors` | What non-document node types exist, and which resolver owns each |
| `shelves` | How the corpus is partitioned, and what each partition means |
| `kinds` | What each species of document is, what it requires, and what it is expected in time to link to |
| `identifier_schemes` | How stable identifiers are shaped, namespaced, and allocated |
| `core` | What an overlay may never remove or redefine |
| `mappings` | How this taxonomy's concepts correspond to another's |
| `projections` | What derived artifacts are generated, and where they land |
| `obligations` | What invariants the corpus commits to, and how much each one matters |
| `controls` | What discharges each obligation, when it runs, and at what posture |

An earlier draft counted twelve and then added two more in the next sentence. Four of those fourteen are gone deliberately, and what each protected survives without its name.

`sequences` was folded into windowed relation participation on kinds (below). `profiles` are publisher-shipped overlays ([distribution and federation](distribution-and-federation.md#profiles-are-publisher-overlays)). `compatibility` named the engine's fixed measurement dimensions, which no taxonomy could legally vary. A declaration with one legal value is an engine constant. `vocabularies` remains as authoring syntax — a named value set that facets reference. It is validated as part of `facets`, and it is not a concept that anyone must learn first.

The count does not move when an adopter serves a filtered audience. An **export profile** is an entry under `projections`, with a named audience, a filter over facet values, and a tombstone grain. It is not a declaration of its own. The reason is the one that removed `profiles` and `compatibility`: a use of an existing mechanism earns no name of its own ([distribution and federation](distribution-and-federation.md#an-export-profile-carries-a-filter), [Q17](decisions.md#q17--governed-access-and-the-solution-layer)).

The count also does not move when a corpus imports content from a system that it does not govern. The pin is an anchor kind with one resolver, and the imported text is a `transcription` projection over that pin. Neither half is new, and [Q19](decisions.md#q19--inbound-integration-an-external-system-of-record) closed on that reading.

Two declarations arrived from the assurance model, and the count went from eleven to thirteen. [The assurance model](assurance-model.md#obligations-are-data) writes `obligations` and `controls` as blocks of a taxonomy, and the language had no room for either one. The test that removed `profiles` also applies to these two, and both pass it. An obligation is not a species of document, and it is not a property of one. It is a claim about the corpus, and every other declaration describes documents or the links between them. A facet that carried the claim would attach it to one document at a time. A projection that carried it would make the generated register the source of the binding rather than the view of it, which [the assurance model](assurance-model.md) refuses.

The price is the one this section states for any root. To add a root is a meta-schema change, and this change also cost the sublanguage a rule. Both blocks are keyed by the identifier, and every identifier that [the assurance model](assurance-model.md) writes holds a hyphen, so [a segment](#the--reference-sublanguage) now admits one. The key is the identifier because an address never reaches inside a list. A bundle that adds a kind also adds the obligations that its rules serve, and each such entry needs an address of its own.

One declaration is here that no earlier draft had: `anchors`. Relation endpoints referenced anchor kinds (`code_path`) that nothing ever declared. Identity, resolver ownership, and referential integrity for anchors all hung on a name that was used but never defined. The count went up because a real corner of the model was missing, which is the one honest reason that it may.

**`{shelf}` in a projection output is the folder that the path of the shelf opens with.** The engine takes the text of the `path` before the first `*`, `?`, `[` or `{`, and it drops a `/` at the end. So `docs/decisions/**` and `docs/decisions/{domain}/*.md` both give `docs/decisions`, and `{shelf}/README.md` is `docs/decisions/README.md`. The name of the shelf has no effect. A path that is one file, such as `docs/charter.md`, opens with no folder, so write a literal output for that shelf. A shelf whose path opens with `{root}` has one folder under each corpus root, and `{shelf}` is then each of those folders. A `shelf_index` or a `shelf_sections` writes one file in each, and each file lists the documents under its own folder. An output with no `{shelf}` is one file, and it lists the whole shelf ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)).

**An output that opens with `{root}` or `{root:<id>}` goes into one corpus root.** `{root}/INDEX.md` is under the one root of the corpus. Under more than one root it is refused, because an output is one path. `{root:planner}/INDEX.md` is under the root with the identifier `planner`, which `corpus.roots` gives where it is a mapping. An identifier that no root has is refused, and the message lists the identifiers. The placeholder must be the whole first segment, with a segment after it. An output with one of these forms and `{shelf}` is refused, because `{shelf}` opens at the repository root. The root says where the file goes, and the file lists the whole shelf, from every root. The `taxonomy resolve` of a consumer fills the output, and each refusal names `projections.<i>.output` and the source that wrote it.

## Purpose is declared, not implied

**Every concrete kind declares the reader intent that it serves**, or inherits it from an [abstract parent](#abstract-kinds). A concrete kind with no purpose fails schema validation.

This makes the genre-theoretic definition operational: a genre is a socially recognized type, defined by a shared *purpose* and *form*. The rest of a kind declaration — sections, facets, voice — is form. Without purpose, a kind is a shape with no reason. The first question that anyone asks about a corpus ("what is this shelf *for*?") then has no answer in the schema.

Purposes are declared once, at the taxonomy level, and kinds reference them. Several kinds may serve one purpose — a decision record and an architecture note can both serve `rationale`. But a kind that serves two unrelated purposes is a signal to split the kind, and the validator says so.

Purpose does real work downstream:

- **Routing** ([AI integration](ai-integration.md)) matches a task's intent against declared purposes before it matches text. "Why is it like this?" resolves to `rationale` kinds. "what does it do?" resolves to `behavior` kinds. This is a search over intentional structure, not over prose. It is far cheaper and more precise than lexical ranking alone.
- **`headwater explain`** states a document's purpose alongside its kind. A reader who opens a document thus knows what it is *for* before they read it.
- **The core** (below) is expressed in terms of purposes. This lets an adopter rename everything and still run the same method in a recognisable way.

A purpose tells a reader what a kind is for. It does not tell a writer when to write one. So a kind can also declare `write_when`, one sentence that names the event in the work that calls for a document of the kind. An example is "a choice between alternatives was made". A kind that declares none takes the sentence of its nearest ancestor through `is_a`. So an abstract kind can state it once for each kind under it. The member is optional, and a blank sentence is not an answer: `taxonomy validate` refuses it. `headwater taxonomy kinds` prints the sentence, and where no kind in the chain declares one, it prints a fixed sentence that states the gap ([the `headwater taxonomy` contract](../interfaces/headwater-taxonomy.md)).

## Language is declared, not assumed

Every corpus is written in a natural language, in a variant of that language, and sometimes in a controlled profile of that variant. Most systems leave all three implicit. The cost surfaces as style rules that nothing enforces. This project met the cost in its own corpus: the ruling for American spelling lived in an instruction file, and a manual sweep applied it. The schema had no slot to hold the ruling. That is configuration expressed as convention — the failure that this specification exists to remove.

The three axes are different decisions, and a taxonomy must not conflate them:

- **Language and variant** — one BCP 47 tag carries both (`en-US`, `en-GB`, `de-DE`).
- **Controlled profile** — none, or a named profile such as STE house (structural rules) or STE strict (closed dictionary). A profile is a promise about the text, so checks can read it.

Language is the third regime family. A corpus has one default, and a kind may bind a different profile — runbooks in the strict profile, specifications in the house profile. The default is a binding on an ancestor kind. `headwater/standard` binds its `default` regime on `governed_document`, and each kind takes the regime of its nearest ancestor that binds one. The engine has no fallback, so a kind with no such ancestor has no language regime ([HW-DR-0203](../decisions/0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md)). Checks parameterize on the declaration: the spelling lexicon, the sentence-length limits, and the controlled-vocabulary check all read the regime instead of a hard-coded assumption. A check that cannot state its language assumption is not portable between corpora.

### The language regime carries the terms that the corpus retired

A judgment that a term is retired from a corpus is a promise about the text, on the same terms as a spelling lexicon. A judgment that lives in prose and a diff is inherited by nobody, and `retired_terms` is where it becomes data ([evaluation](../evaluations/what-a-check-can-know.md)). Each entry carries the term, a required reason, and an optional replacement. `language.retired_term.used` reads them. This repository declares the stock phrasing that its own contributing guide names in prose, and a copy of the list that the base package ships.

**The base package ships a list, and it is on by default.** `headwater/standard` declares 39 entries on its `default` regime: 11 filler words and 28 wordy phrases. From version 6.0.0, `governed_document` binds that regime, so the list reads each kind under it. 14 of the entries name a replacement and are errors, and the other 25 are warnings ([HW-DR-0196](../decisions/0196-the-standard-package-ships-two-lists-of-retired-terms-on-a-regime-that-no-kind-binds-and-only-a-total-substitution-is-an-error.md)).

**An entry can name the words after which the term is not reported.** `not_after` is a list of words. An occurrence with one of them directly before it is no finding, and every other occurrence in the prose of the sentence still is. `very` carries `not_after: [the]`, because "the very page" means that page and no other. A sentence that holds an exempt occurrence gets no patch.

**A term can be an address or a path.** The check passes over the words in a web address, a mail address or a file path. A term that is itself one of these, such as `www.old.example` or `docs/old.md`, is still found. [`headwater check`](../interfaces/headwater-check.md) states which forms count, and where such a term gets a patch.

**The reason is required, because a retirement with no recorded reason is an authority rank with extra steps.** [Q18](decisions.md#q18--recording-adjudicated-disagreements) refused that shape for adjudication, and it does not improve here.

**The replacement decides fixability.** With one, the fix is a substitution, which meets the mechanical-and-total bar of [the check layer](check-layer.md#fixability), and the check offers a patch. It offers none where `not_after` exempts an occurrence in the sentence, or where the term is part of a longer address or path. Without a replacement, the finding carries remediation prose and no patch. A retired term is the usual case for the first shape. A retired *framing* is the usual case for the second, and no lexicon repairs it for the author. A shorter form that is wrong in some sentences is the second case too. Its entry states the form in the reason and names no replacement.

**The lexicon belongs to the language regime and never to a voice regime.** A voice regime binds per kind, and the `narrative` value exempts a kind from voice rules entirely. A term that this corpus retired is retired in a proposal as much as in a specification. The declaration count does not move, for the reason that it did not move for an export profile. A use of an existing mechanism earns no name of its own.

**A new entry forces a major version where a published kind binds its regime, and the migration state absorbs the existing text.** Such an entry makes checks that passed fail, which breaks the `consequence` dimension below. From `headwater/standard` 6.0.0, a published kind binds `default`, so each new entry on that regime is a major version. An entry on a regime that no published kind binds is a minor version. It moves no check of a corpus that binds nothing to the regime. Its changelog then tells a corpus that did bind the regime which new findings it meets. The rest of this paragraph is about the major version. So the release ships a migration payload, unless the whole regime is a default that the version turns on. The payload already knows which rules it broke for which documents. Those findings are `migration-pending` at `(document, rule)` grain, with an owner and an expiry ([distribution and federation](distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)). No separate grandfathering mechanism is needed, and a mechanism with no owner and no expiry would be worse than this one.

A monolingual corpus declares no `language` facet on documents. Such a facet has one value everywhere, and no check varies on it, so it fails the every-rule-earns-its-place test ([the vision and scope](vision-and-scope.md#design-principles)). A multilingual corpus promotes language to a facet, and the promotion pays for itself at once. Checks select their lexicon per document. The AI surface knows what language it reads and answers in. And a `translation_of` relation becomes declarable, with the standard expectation machinery behind it. When a source document changes, its translations fall stale. That is the ordinary freshness check, not a new mechanism.

**The base package reads the style of prose by default, and one line turns that off.** From version 6.0.0, `headwater/standard` declares `en-US` with `controlled: ste-house` on `default`, and `governed_document` binds it. A kind that an overlay declares with `is_a: governed_document` inherits the binding. A kind with no `is_a` inherits nothing. These are the checks that run:

| what `headwater check` reports | severity |
|---|---|
| a sentence past 25 words | warning |
| a semicolon in running prose | warning |
| a contraction | error |
| a British spelling from a built-in list of 24 | error |
| a retired term that names a replacement | error |
| a retired term that names none | warning |

The built-in list does not hold every British spelling. For example, `colour` is not on it and gives no finding. The `spellings` member of a language regime adds more ([below](#the-language-regime-extends-the-spelling-table)).

To turn all of it off, an adopter writes this overlay:

```yaml
remove: [kinds.governed_document.language]
```

To turn it off for one kind, the adopter binds that kind to a regime that checks nothing. This overlay does it for `decision`:

```yaml
add:
  regimes.language.unchecked: {tag: en-US, controlled: none}
  kinds.decision.language: unchecked
```

`exempt` turns off one check ([below](#the-language-regime-exempts-one-check-by-name)), and `remove: [regimes.language.default.retired_terms]` turns off the shipped list. The doctrine page of the starter kit gives an adopter the same lines.

**This reverses an earlier rule.** Until 5.x, every package that this project published declared `controlled: none`. The reason was that a profile that a package turns on meets an adopted corpus with a wall of findings on its first run ([Q3](decisions.md#q3--how-much-of-the-default-taxonomy-ships-in-the-box)). [HW-DR-0056](../decisions/0056-a-language-regime-reaches-prose-through-a-kind-so-the-starter-kit-s-doctrine-carries-the-writing-profile.md) was the ruling. The owner ruled the other way on 2026-12-26. The reason is still true of an existing tree, and [HW-DR-0203](../decisions/0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md) states the counts. A new repository does not meet that wall, because a document from `headwater new` gives no style finding. An existing tree has three exits: `headwater check --fix`, adoption debt through `headwater infer --write`, and the line above.

### The language regime extends the spelling table

The language rule holds a built-in table of 24 British spellings, and it reads that table only under the tag `en-US`. A regime adds words through its `spellings` member, a map from the spelling it refuses to the spelling it writes (#1471). The owner ruled on 2026-11-30 that the table is open to an overlay in this way.

**A declared word applies under any tag, and the rule reads it before the built-in table.** The author stated each entry, so nothing has to come from the tag. A declared entry for a built-in word replaces the built-in form. The finding is the spelling finding that the built-in table raises, with a patch that keeps the case of the first letter.

**A key is one word.** The rule compares each word of a sentence with the keys in lower case, so a key of two words never matches.

**A spelling is not a retired term.** A retired term owes a reason, and it applies whatever the tag says. A spelling owes no reason, because the tag is the reason. So a spelling carries no `reason`, and its finding names the tag.

**A package release that adds a spelling forces a major version**, for the reason that a retired term does. The new word makes checks that passed fail, and the migration state absorbs the existing text.

### The language regime exempts one check by name

The rule `language.controlled.not_met` is four checks. A regime runs them where the engine knows its `controlled` profile, and the spelling check also needs a table to read. `exempt` is a list of the checks that the regime does not run. The set is closed: `sentence_length`, `semicolon`, `contraction` and `spelling`. An absent member exempts nothing. This overlay turns off the semicolon check of a regime that a package declares:

```yaml
add:
  regimes.language.default.exempt: [semicolon]
```

**`spelling` covers the built-in table and the `spellings` of the regime.** A retired term is not in the set, because an overlay turns one off when it removes the entry. [HW-DR-0201](../decisions/0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md) records the four names and the reasons.

### A tag such as en-GB or en-AU states British or Australian spelling

To write British or Australian English, a corpus states one tag, in its overlay or in the layer of a hub package. The tag for Australian English is `en-AU`, and the tag for British English is `en-GB`:

```yaml
override:
  regimes.language.default.tag: en-GB
```

**Each tag other than `en-US` turns off the built-in table of American spelling.** The engine then reports no spelling, except the pairs that the regime declares in `spellings`. The engine has no British list and no Australian list, so it does not check that a word is British or Australian. The standard package declares `en-US`, so a corpus that states nothing keeps American spelling. Each English tag, such as `en-US`, `en-GB` or `en-AU`, also makes `headwater route` read its list of English function words ([HW-DR-0208](../decisions/0208-route-reads-a-built-in-list-of-english-function-words-for-a-document-under-an-english-language-regime.md)).

**Such a tag reports no American form by itself.** Of the 24 American forms in the table, 18 are correct in some British use. Two examples are the verb `license` and the `-ize` forms of Oxford spelling. A corpus that refuses an American form declares the pair in `spellings`, such as `{behavior: behaviour}`. The rule reads a declared word under any tag. [HW-DR-0206](../decisions/0206-british-spelling-is-the-tag-en-gb-it-reports-no-american-form-by-itself-and-a-required-heading-is-not-read-for-its-words.md) states the counts.

### A heading that the contract requires is not read for its words

The heading of a required section is the text of the taxonomy, and the author of a document cannot change it. So `language.controlled.not_met` and `language.retired_term.used` do not read such a heading under any tag, and `headwater check --fix` leaves its bytes as they are.

A heading is a required heading where it satisfies `section.required.missing` for any section that the kind can require. That set includes the sections of a parent kind, and the sections of `require_when` whose condition does not hold now. The rules read the text under the heading and every other heading.

### A regime also reaches front-door prose outside the root

The prose that a stranger reads first is usually outside the corpus root: a `README.md` at the repository root, or a contributing guide under `.github/`. Such a file has no front matter, and that is correct, so it does not belong in the root ([HW-DR-0029](../decisions/0029-q29-whether-a-corpus-root-may-contain-code-and-what-an-interface-contract-may-reach.md)). A language regime reaches it by a second route. The regime lists the paths it binds under `outside_root`, and the adopter writes that list in their own overlay.

Such a path is not a document. It has no kind, no front matter, no identifier and no lifecycle state, and it is not a member of the census. Three rules read it: `language.controlled.not_met`, `language.retired_term.used` and `language.source_form.not_met`. No other rule reads it. So `facet.required.missing` never asks a README for front matter, `voice.forbidden_construction` does not apply, and no link rule reads its links. [HW-DR-0084](../decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md) is the ruling, and it states what the engine refuses in the list and how the report counts such a path. The census report counts such paths on a line of their own, and they do not change the count of files under the root. `taxonomy resolve` refuses a pattern that leaves the repository. `headwater check` reports four entries as errors. The four are an unmatched pattern, a pattern that matches a path under the root, a path that two regimes list, and a symlink.

## Relation families and nuclearity

Every relation type carries two properties — one chosen, one usually inherited. Together they turn a flat link set into a structure that the engine can reason about.

### Family

Every relation belongs to exactly one of six families:

| Family | Meaning | Default nuclearity | Lifecycle-sensitive |
|---|---|---|---|
| `succession` | One artifact replaces or revises another | multinuclear | yes |
| `derivation` | One artifact is generated or distilled from another | nucleus–satellite | yes |
| `governance` | One artifact constrains another, or constrains code | — | yes |
| `evidence` | One artifact substantiates a claim in another | — | no |
| `composition` | One artifact is part of another | nucleus–satellite | yes |
| `association` | Related, with no stronger claim | multinuclear | no |

The `evidence` family cannot say which end substantiates the other, for the reason it cannot name a nucleus below. So a relation of the family declares `evidence_at: from` when the source is the evidence, as `discharges` does. A relation that declares nothing reads as `to`. A relation of another family has no end that is the evidence, so validation refuses the member there ([HW-DR-0103](../decisions/0103-an-evidence-relation-declares-which-end-is-the-evidence-and-discharges-declares-the-source.md)).

The fixed family set is deliberate. Open relation vocabularies sprawl, and readers apply them inconsistently once the list passes about a dozen entries. Decades of discourse annotation agree on that finding. A family supplies default semantics, so a new relation type inherits sensible checking without a declaration of its own. The validator can also flag a taxonomy that grew five near-synonymous relations inside one family.

### Nuclearity

A relation is **multinuclear** (both ends stand alone) or **nucleus–satellite** (one end supports the other and cannot stand without it). The family supplies the default. A relation type that contradicts its family's default must say so explicitly, and `taxonomy audit` reports every override. When a family is overridden more often than followed, the audit reports the family declaration itself as misassigned. That is a finding with an owner and a remediation (reassign the members, or change the default), not an observation left in a report.

One thing that the family cannot supply is *which end* is the nucleus, because relation direction is the choice of the taxonomy author. An author may spell a derivation `derives_from` or in the opposite direction, and a composition `part_of` or `comprises`. The family is the same in both spellings. Nucleus–satellite relation types thus always name their nucleus end.

This asymmetry pays for itself in four places:

- **Lifecycle inheritance.** A satellite inherits declared facets from its nucleus. A generated rule that derives from a superseded standard is stale the moment the standard is superseded. The engine detects this structurally, with no separate check.
- **Context pruning.** When an agent's context budget binds, the engine drops satellites before nuclei ([AI integration](ai-integration.md)). To drop the standard and keep its teaser is exactly backwards, and without nuclearity the engine cannot tell.
- **Orphan detection.** An unlinked nucleus is a real finding: something exists that nothing points at. An unlinked satellite is a *generation* bug — different severity, different owner, different fix. To conflate the two produces noise that is suppressed wholesale.
- **Deletion safety.** To remove a nucleus that still has live satellites is a finding. To remove a satellite is free.

### Reading precedence is derived

When two documents are linked, no declaration states which one governs the reading. Properties already declared entail it. The earlier per-relation `dominance` field was cut when the entailment was noticed:

- **On a nucleus–satellite relation, the nucleus governs.** A satellite supports the other end and cannot stand without it. A document that cannot stand alone cannot have its purpose govern the reading of the document that it depends on.
- **On succession, the successor governs.** That is the whole meaning of the family: the successor is the one that governs behavior now.
- **On governance between two documents, the source governs.** The family means that the source constrains the target. A reader who wants to know what holds reads the constraint first.
- **Everything else carries no reading order.** `conflicts_with` and `is_alternative_to` assert exactly that neither end subordinates the other, and to impose an order would misstate the relation. Evidence is the same case. An artifact that substantiates a claim does not govern the reading of the document that makes the claim.

The four clauses are total over the six families, which the earlier three were not.

**The governance clause is a correction.** The earlier list stopped at succession, so a governance edge between two documents fell to the last clause and carried no reading order at all. That contradicts what the family means. The cut `dominance` field held this one case and nothing else. The core-concepts review removed it as redundant wherever nuclearity or succession decided the order, and unused where they did not. The first half of that reading was right. The second was not, because governance is precisely where nothing else decided the order, and the review read silence as no demand. The clause replaces the field, because the family already states the answer and no taxonomy needs to repeat it.

**Reading precedence is not nuclearity.** A governance relation still declares no nuclearity, and the family table's cell stays blank. Nuclearity asks whether an end stands alone, and a constrained document stands alone perfectly well. Reading precedence asks which end a reader consults first. This family answers the two questions differently, which is why one declaration could never have served both.

The engine uses the derived precedence in three places. It orders routing results, chooses which document a conflict is reported against, and decides reading order in generated indexes. A real corpus may still produce a multinuclear, non-succession relation whose ends genuinely need an order. That outcome is the case to reintroduce a declaration, and that is the time to argue it.

### The decision-relation vocabulary

Succession is the temporal axis, and on its own it is not enough. Two decisions can both be current and contradict each other. One decision can constrain another and not replace it. Neither is expressible with `supersedes` alone, and neither is detectable by any reciprocity check.

The default taxonomy therefore adopts the decision-relation set from Kruchten's ontology of architectural design decisions, each assigned to a family:

| Relation | Family | Claim |
|---|---|---|
| `supersedes` | succession | Replaces a prior decision |
| `overrides` | succession | Displaces a prior decision's effect and does not retire it |
| `constrains` | governance | Narrows what the target may decide |
| `forbids` | governance | Rules out an option in the target's space |
| `enables` | governance | Makes the target decidable — the weak form of `constrains` |
| `does_not_comply_with` | governance | Records a known, deliberate violation |
| `subsumes` | composition | Is wider than, and implies, the target |
| `comprises` | composition | Is made up of the target decisions |
| `conflicts_with` | association | Contradicts the target |
| `is_alternative_to` | association | Was a considered alternative |
| `is_bound_to` | association | Must change together with the target |
| `traces_to` | evidence | Derives from a requirement, driver, or source |

To adopt a published vocabulary rather than invent one is deliberate. This set was in use and under criticism for two decades, and the arguments about where its edges sit already occurred.

**`overrides` is the adjudication edge, and [Q18](decisions.md#q18--recording-adjudicated-disagreements) closed on it.** A human who settles a live disagreement writes a decision, and that decision overrides the one whose effect it displaces. The claim in the table above states the semantics exactly: the loser stays, and only its effect goes. So `overrides` declares an inverse and required reciprocity, in the way that `supersedes` does. Without the inverse, a reader who arrives at the losing document learns nothing, and `check --fix` has no back-link to write. The edge carries a `scope` attribute that names the part of the loser it displaces. So one loser can carry several winners, each for a different part. The base declares it ([HW-DR-0120](../decisions/0120-an-overrides-edge-carries-its-scope-and-the-base-enables-it.md)).

Four checks come with it, none of which succession alone can express:

- two `current` decisions joined by `conflicts_with` — an incoherent corpus state.
- a decision `constrains`-linked to a superseded one — the constraint may be void.
- `forbids` and `enables` edges that assert opposite things about one option.
- a `does_not_comply_with` edge that points at a `current` standard, which is a registered deviation and must carry an owner and an expiry.

A taxonomy may enable any subset. The default enables five: `supersedes`, `overrides`, `conflicts_with`, `constrains`, and `traces_to`. This keeps the live-conflict and void-constraint checks, at the cost of the `forbids`/`enables` and `does_not_comply_with` checks. Those checks belong to the regulated column of the worked example anyway, and they arrive with the regulated platform's overlay as *additions*.

**A sixth default relation comes from outside this vocabulary, and the count above hid the need for it.** Every relation in the table runs between decisions, because that is what an ontology of decisions contains. A default drawn only from this table thus gives a corpus no edge to code. A behavior-serving kind then has no permitted edge at all, and every document of that kind is an orphan finding. The base therefore also enables `governs`, from a governed document to the `code_path` anchor. It carries write-time impact detection ([AI integration](ai-integration.md)), and [the vision and scope](vision-and-scope.md)'s promise that a code path resolves to its governing documents rests on it. The [first-run walkthrough](../evaluations/default-taxonomy-first-run.md) found this only when it wrote the base out as YAML. No reading of the table shows it.

An earlier draft enabled all twelve and expected a small team's overlay to remove most of them. That was backwards twice over. Defaults are the learnability surface for exactly the adopter ([the vision and scope](vision-and-scope.md#who-this-is-for)) with no taxonomist on staff. And the design's own sprawl warning — readers apply relation sets inconsistently past about a dozen entries — was aimed at its own default. A first taxonomy experience that consists of `remove:` lines is friction spent to delete things that nobody asked for.

**Defined and enabled are distinct states, and both have semantics.** The *package* defines the full vocabulary — endpoints, family, generated checks, doctrine — as a library of complete, named declarations. A *taxonomy* enables a relation when it carries the declaration in the resolved result. The base pulls in six. An overlay enables another by reference (`add: {relations.forbids: $package.optional.forbids}`), with no restatement, through the same `$`-reference syntax that vocabularies already use. A defined-but-unenabled relation does not exist as far as a corpus is concerned. An edge that names it is an ordinary unknown-relation finding, the relation generates no checks, and it appears in no template. This is what makes the minimal default nearly free for the regulated adopter — to enable the rest is a line per relation, not a redeclaration.

**Past relations, enabling by reference needs a bundle.** One line works for a relation in this vocabulary, because such a relation references only kinds that the base already has. An optional *kind* does not. `kinds.control` needs a purpose, an identifier scheme, facets, a shelf, and the relations that make it more than a shape. One `add` line for it produces five dangling references. Optional content therefore ships as a **bundle**: a named, add-only publisher overlay with a declared dependency closure ([distribution and federation](distribution-and-federation.md#bundles-are-publisher-overlays-in-the-other-direction)). A bundle holds no `override` and no `remove`, so any subset of bundles commutes and resolves under the confluence check that the resolver already runs. [Abstract kinds](#abstract-kinds) are what make that possible. A bundle's new kind names `governed_document` as its parent, and joins the base relations with no endpoint edit. No bundle thus has to override an endpoint list.

### Who creates each edge

**Every relation declares `created_by`**, from a closed set: `author`, `scaffold`, `generator`, `hook`, `agent`, `import`. It is required, and a taxonomy that omits it fails validation.

This exists because of the single most consistent finding in the traceability literature. Trace links decay when their creation costs the author and benefits someone else later. The field forces the question at design time — *what creates this edge, and who pays?* — not after the corpus quietly stops maintenance of the edge.

It is also measurable after the fact. `headwater taxonomy audit` reports edge counts and staleness by creator. A relation declared `created_by: author` but present on 4% of eligible documents visibly receives no maintenance. The remedy is usually to move it to `scaffold` or `generator`, not to exhort authors harder.

The default taxonomy assumes that remedy from the start. **No relation that it enables is `created_by: author`.** That value is reserved for overlay additions which an adopter explicitly chooses.

An earlier statement of this rule named scaffold, generator, and hook as the permitted creators, and the base contradicts it. A scaffold proposes `supersedes`. Nothing mechanical proposes the other four. `governs` and `traces_to` are `created_by: agent`, because an agent judges which file or document the edge names. The agent writes the line with `headwater new --relates` or by hand, and the merge ruling on a reviewed pull request accepts it ([HW-DR-0104](../decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md), which supersedes HW-DR-0083). `conflicts_with` and `constrains` come from the coherence sweep, which is also an agent. The narrower rule is the one that does the intended work, because the claim under test is that unassisted human capture decays.

The claim that assisted authoring raises edge capture is the strongest and least-tested in the system ([HW-EVAL-theoretical-foundations](../evaluations/theoretical-foundations.md#what-the-theory-did-not-settle)). A default that only works if the claim holds is a bet, and a default that survives when the claim fails is a design. Four of the base's five edges depend on that claim. `taxonomy audit` reports edge counts and staleness by creator, so the dependence is measurable rather than assumed.

### Endpoints are the only permission

A relation declares its endpoints, and nothing else declares them.

An earlier draft also listed permitted relations on each kind, under `relations.may`. The two declarations fixed the same set of permitted pairs, from opposite ends, and no rule made them agree. A taxonomy where `supersedes.from` named a kind whose `may` omitted it passed validation, and the relation was unusable in that taxonomy.

That is the failure that [placement is primary](#placement-is-primary-metadata-fills-the-gap) forbids for the discriminator facet. A second statement of one fact in time disagrees with the first. The rule was right and it was not applied here. So `may` is gone. The permitted set for a kind is derived — every relation whose `from` names the kind, plus the inverse of every relation whose `to` names it.

The reading need that `may` served is real, and it survives without a declaration. `headwater explain <path>` prints the permitted relations for a document, and the template for a kind offers them. A declaration that exists to be read is a projection, not a source.

### Instance attributes, and which end owns each one

An edge carries data of its own. [Q20](decisions.md#q20--where-scent-lives) puts an optional cue on a reference, and an importer records the upstream revision that it checked an edge against ([Q19](decisions.md#q19--inbound-integration-an-external-system-of-record)). Neither fits on a bare pointer, so a relation type declares the attributes that its instances may take.

```yaml
relations:
  cites:
    family: association
    from: [governed_document]
    to:   [governed_document]
    attributes:
      cue: {type: string, owner: source}   # why this reference, from here

  traces_to:
    family: evidence
    from: [specification]
    to:   [ado_work_item]
    created_by: import
    attributes:
      verified_revision: {type: string, owner: edge}   # the pinned revision this edge was checked against
```

Three rules keep the attribute surface from becoming the ungoverned second syntax that [Q4](decisions.md#q4--relation-storage) just closed.

**Declared, not free.** An attribute that the relation type does not declare is a finding. The meta-schema owns the attribute declaration, exactly as it owns a facet declaration.

**The value space is a facet's value space.** A free scalar, a date, an enum with a controlled vocabulary, or a list of any of those. Never a reference. [The conceptual model](conceptual-model.md#facet) removed reference-valued facets because they were a second ungoverned edge mechanism, and a reference-valued attribute would be a third one. A connection is a relation. An edge that needs to point at a node is a request to make the edge a node. That is a change to the model, not a type in this table.

[Q18](decisions.md#q18--recording-adjudicated-disagreements) held that request and gave it back. An adjudication needs a named adjudicator, a date, a scope, and a reason, and a thing with all four is a document. So the model change is refused, and the surface stays as this section describes it. An earlier draft showed `adjudicated_by` and `adjudicated_on` on a `conflicts_with` edge, and both are gone.

**One owning end.** `owner` is `source`, `target`, or `edge`. A source-owned attribute on a symmetric relation gives one value per direction, which is what a cue needs. On a relation that declares an `inverse`, a source-owned attribute belongs to the document that writes the relation's own name. The inverse half on the target repeats the value. A back-link whose value differs from its source is a finding, and `check --fix` writes the value of the source onto it. The `scope` of `overrides` is the case. An edge-owned attribute declared at both ends with different values is a finding, and no fix resolves it, because reconciliation is a judgment.

`created_by` stays a property of the relation type and does not move here. It states an intent about who maintains the edges of that type, and [`taxonomy audit`](#who-creates-each-edge) measures the intent against a real corpus. A per-instance value would answer a different question and would leave that measurement with no baseline.

### Lineage aligns with PROV

The `derivation` and `succession` families map onto W3C PROV: `derives_from` to `prov:wasDerivedFrom`, `supersedes` to `prov:wasRevisionOf`, and generated projections to `prov:wasGeneratedBy`. Alignment is deliberate — provenance is a solved modeling problem. A match with a standard costs nothing, and it makes the graph interoperable with tooling that already exists.

It also brings PROV's agent dimension, which now matters: humans, agents, and both together draft documents. See [authoring and lifecycle](authoring-and-lifecycle.md#provenance-is-recorded-not-assumed).

**The alignment stops one field short, and the specification says so rather than implying more.** PROV records what happened to an entity and who took part. It has no vocabulary for endorsement, so it cannot say that a party stands behind a result. `accepted_by` is that addition, and the [warrant](conceptual-model.md#warrant) is what makes the addition visible. PROV does supply one warrant value under a standard name. `prov:Quotation` is the repeat of part or all of an entity by somebody who may not be its original author. That is the `transcribed` value exactly ([HW-EVAL-adjacent-work §P](../evaluations/adjacent-work.md#p--provenance-endorsement-and-the-record-of-a-judgment)).

### Behavior at the limits

A real corpus finds the edges of this machinery quickly. Every case below is declared here, not left for an implementation accident to settle. All of them are generated Graph checks ([the check layer](check-layer.md)) — they come with the family, not with adopter code.

- **Succession, derivation, and composition are acyclic.** `A supersedes A`, a mutual succession, or a longer cycle leaves a corpus with no live end. A `derives_from` loop means that satellite inheritance never terminates. A `comprises` cycle is nonsense. All three families reject self-reference and cycles. Association may legitimately cycle. Governance and evidence edges are directed, so their cycles are expressible — and **legal**. Two decisions genuinely can constrain each other, and evidence can be mutual. Nothing downstream depends on an order over these families — no inheritance, no live end, no part-of hierarchy — so a cycle breaks no semantics. Acyclicity is confined to the three families where a cycle destroys what the family means, not applied wherever it sounds hygienic. Self-reference stays invalid in every family except association. A document that constrains or evidences itself is a modeling error, not a relationship.
- **Unwarranted content may not govern the reading of warranted content.** [Reading precedence](#reading-precedence-is-derived) says which end of an edge governs. Where that end carries the `asserted` [warrant](conceptual-model.md#warrant) and the other end does not, the edge is a finding. One rule covers three cases. An asserted standard constrains an accepted specification. An asserted successor displaces an accepted decision. An asserted nucleus carries an accepted satellite. A list of forbidden relations would miss the next relation that an adopter adds. The rule is silent about an edge that ends on an anchor, because such an edge carries no reading precedence ([Q15](decisions.md#q15--a-synthesized-content-tier)).
- **Duplicate edges collapse to one, with a finding.** Two identical declarations of one relation between the same endpoints are a single edge and an advisory finding. The cause is usually a merge artifact, never a stronger claim.
- **Inverses that disagree are a finding, not a choice.** Where both ends author their half, the halves can disagree — B names a successor that is not the document that names B. The engine prefers neither side. It reports the pair, and the corpus is incoherent there until an author resolves it.
- **A satellite with two nuclei inherits nothing contested.** Where the inherited facet values agree, inheritance proceeds. Where they disagree — one nucleus `current`, the other `superseded` — the engine does not silently pick a value. The conflict is a finding against the satellite. A satellite that declares a value that its nucleus also supplies keeps its local value, and the divergence is itself a finding. Silent shadowing is how inherited staleness disappears.
- **Anchors are endpoints without document semantics.** Nuclearity, reading precedence, and lifecycle interaction are defined between documents. A relation that ends on an external anchor carries none of them. An anchor has no purpose and no lifecycle, which is why the family table's nuclearity cells are blank for governance and evidence. What an anchor endpoint does carry is **identity**. Each anchor type is declared in `anchors` and owned by exactly one resolver. Anchor strings are normalized before comparison, so two spellings of one target are one node. An anchor that no resolver claims is a finding. Write-time impact detection ([AI integration](ai-integration.md)) fires on these identities, so anchor resolution is a correctness root, not an edge case. **A resolver reads repository content or a committed snapshot, and never a live service.** That keeps check time offline ([the vision and scope](vision-and-scope.md#non-negotiables)) and it makes a resolution result reproducible. Two cases already rest on the rule: a requirements snapshot ([Q19](decisions.md#q19--inbound-integration-an-external-system-of-record)) and a pinned corpus export at the federation tier ([distribution and federation](distribution-and-federation.md#the-tier-above-a-corpus-harvests-it)). **Resolution has three outcomes.** An anchor resolves, or it fails to resolve, or the source that owns it withheld the target under a declared export filter. The third outcome is `withheld`, and it is never counted as the second. One is somebody's declared decision, and the other is a defect ([Q17](decisions.md#q17--governed-access-and-the-solution-layer)).
- **An anchor kind can declare a governed scope, and an entry of it can name the kinds whose edges satisfy it.** `anchors.<kind>.scope` lists the files that the corpus expects a `governance` edge onto that anchor kind to reach. Each entry is a pattern over the tree, or a mapping with `pattern` and `reached_by`. `reached_by` names the kinds whose edges satisfy the entry. A listed kind admits every kind that descends from it, as a relation endpoint does, so an abstract kind is a legal name. An entry with no list accepts an edge from a document of any kind. When two entries admit one file, the file is governed if any one of them is satisfied. So a corpus that wants the strict reading does not also declare an entry with no list over the same files (#2459). An entry written as a mapping can also name a `marker`, one file name such as `pom.xml`. Under a marker, the unit of a file is the deepest folder above it that holds a marker file of the entry. A nested module is its own unit, and a file with no marker folder above it reads per file. A rule that reads the governed scope then reports a folder that nothing reaches once, and not once for each file ([HW-DR-0175](../decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md)).

### Disagreement is adjudicated, not ranked

Two documents can both be current, both be well-formed, and disagree on a fact — a standard says one thing, a specification another. An earlier draft answered this with a per-kind **authority rank** consumed by an `on_disagreement` rule. It is cut, for three reasons that survive any rewording:

- **The trigger is unobservable.** To detect that two documents disagree *on a fact* is to reason about what prose asserts. [The conceptual model](conceptual-model.md#two-layers-terminology-and-assertions) explicitly forswears that, and [the assurance model](assurance-model.md#declaration-moves-the-boundary) confirms that it is undecidable structurally. The rule could only ever fire *after* a human or a coherence-sweep finding already identified the disagreement.
- **At that point, the adjudication is the data.** Whoever identified the disagreement knows which side is right for this case. [The assurance model](assurance-model.md)'s design rule says to record that judgment — as a declared edge, a correction, or a succession. It says not to pre-answer the judgment with a scalar that someone chose before the question existed.
- **A scalar cannot express the semantics that the prose demanded.** "A specification outranks a standard about its own component and is silent about anything else" is scoped precedence. `authority: 20` is a global ordering, which is exactly the backwards behavior that the old prose warned against.

What survives needs no numbers: where sources conflict and no declared adjudication exists, an agent cites both and flags the conflict ([AI integration](ai-integration.md)).

**The positive half is settled, and it needs no declaration either** ([Q18](decisions.md#q18--recording-adjudicated-disagreements)). An adjudication is a decision, written by a human, and it carries `overrides` against the document whose effect it displaces. The adjudicator is the name in `accepted_by`, which the engine already enforces. The scope is the `scope` attribute on the edge, and the prose. Readers and agents inherit the ruling through derived reading precedence, because the successor governs on a succession edge. A later document may supersede the adjudication, which is what a lifecycle is for.

Three properties follow, and each one was a reason to cut the rank. The judgment happens once, when a human writes the document. It is recorded as data, so everything downstream is ordinary graph work ([the assurance model](assurance-model.md#declaration-moves-the-boundary)). And the precedence is scoped, because the `scope` attribute and the endpoints scope it.

## Contract sidecars: the specification as oracle

Prose is canonical for meaning and hopeless for precision. A component may therefore carry a **contract sidecar**: machine-verifiable artifacts beside the prose. Examples are schemas, interface descriptions, metric definitions, and structured acceptance criteria that carry stable identifiers.

```
specifications/ingest/parser/
  functional.md          # prose: what it does and why — canonical for meaning
  technical.md           # prose: how it is realized
  contracts/
    input.schema.json    # canonical for shape
    acceptance.yml       # identified, structured criteria
```

The prose stays canonical for intent, and the sidecar is canonical for the exact shape. The prose references the sidecar and does not restate it. This is decomposition by **validation regime**. The two halves are checked by different means. It is not a new shelf and not a file split for its own sake.

What this unlocks is the more interesting part. Structured acceptance criteria with stable identifiers are a **test oracle**. The engine can derive a conformance check from the specification. Nobody then writes the check alongside the specification, and the check does not drift from it. The check asks the corpus what should be true, so coverage follows the specification automatically, with no parallel maintenance.

That closes the loop that the whole system is built around. A specification that can generate the check that proves it is a specification that cannot quietly become false. That is the strongest available form of "documentation describes what is". It also sets an important boundary: a generated check confirms *structure*, never meaning. A criterion can be present, well-formed, mechanically satisfied, and still describe the wrong behavior. Structural conformance is a floor, and the audit layer ([the assurance model](assurance-model.md)) is the ceiling.

Sidecars are optional. A component with nothing mechanically checkable carries none, and the taxonomy declares which kinds may have them.

## Participation expectations

A kind may declare that its documents are **expected to participate** in a relation. A document of this kind, in a given state, should acquire the named relation to another document within a window.

```yaml
kinds:
  decision:
    relations:
      expect:
        - id: decision-realized
          relation: implemented_by
          to_kind: specification
          when: {status: current}
          within: 90d
          since: state_entered
          severity: warn
          rationale: a decision nothing implements is either not a decision or not done
```

**`to_kind` is optional, and its absence widens the expectation.** Where an expectation names a `to_kind`, only a target document of that kind satisfies it. Where it names none, any edge over that relation satisfies it, whether or not the relation admits the kind at its far end. The expectation reads the relation and never the `to:` list. So an expectation over a relation with two target kinds either names one of the two or names neither. The finding text follows the declaration: it names the target kind where the expectation named one, and the relation alone where it did not.

**Admissibility at the target end is a different rule, and an absent `to_kind` does not take it over.** `relation.endpoint.not_permitted` reports an edge to a kind the relation's `to:` list does not name, and it reports it as an error. So a corpus that declares an edge the relation does not admit already fails a strict run, and the expectation stays silent about it. Read the pair together: one rule asks whether the edge is there, and the other asks whether it was allowed.

An earlier draft declared these as a separate top-level concept, `sequences`, sold as chains. Every declared chain was in fact a single hop: *kind + state ⇒ expected relation, within window*. A chain is three expectations that share endpoints. A single hop is a state-conditional, windowed, detective-posture participation constraint — the `required` end of the cardinality spectrum that a relation already has, plus a clock. So it is declared on the kind, beside the other obligations that a kind carries, and the separate concept is gone. What it models is unchanged: genre theory's *genre system* — proposal → decision → specification → evidence, and incident → postmortem → standard change.

Expectations catch a failure class that nothing else catches. Every check in [the assurance model](assurance-model.md) validates artifacts that exist. An expectation finds the artifact that **should exist and does not**. Examples are the accepted proposal that nobody implemented, the incident with no postmortem, and the decision that never reached a specification. That is the drift that people actually complain about. It is invisible to link and front-matter validation, because there is nothing malformed to find.

**The window has a declared origin.** `within: 90d` is meaningless until the question *ninety days from what?* has an answer in the graph. The earlier draft had none — no state-entry or creation date existed anywhere, which made the flagship absence check uncomputable from declared data. So the origin is now part of the declaration: `since:` names an engine-significant date role — `state_entered` (stamped by the transition that put the document in the state that triggers the expectation) or `created` for expectations with no state condition. An expectation whose origin facet is not required on the kind that declares it fails `taxonomy validate`. This keeps the check pure ([the check layer](check-layer.md)): origin date plus injected clock, no history walk, no git archaeology.

**The origin is maintained, not merely present.** A window computed from a date that nothing defends is a window that silently never starts, so the stamp carries a contract of its own:

- Its correct value is the date that the transition *landed*, not the date that someone noticed. Whatever performs the transition stamps it — scaffold, hook, agent, or author. A generated change-scoped check ([`needs_prior`](check-layer.md#temporal-inputs-the-clock-and-the-prior-version)) enforces the pairing. A diff that moves the state facet but not the state-entry date is a finding. A stamp later than the injected clock, or earlier than the prior stamp, is also a finding. The contract is checked at the only moment that it is cheaply fixable — while the transition is still in the diff.
- `check --fix` stamps the date only when the transition sits in the same diff. It never reconstructs a missing date after the fact. An invented origin silently rewrites every window measured from it. A human enters a lost entry date, or it stays a finding.
- State changes caused by edges stamp too. `on_target: {set_state: superseded}` sets the target's state-entry date in the same operation. A state change with no stamp is a defect regardless of what caused the change.
- **Re-entry into a state resets the window, deliberately.** The state-entry date describes the current state's entry, so a lifecycle machine with a cycle re-arms any expectation conditioned on the re-entered state. That is usually the right semantics — re-acceptance restarts the clock on realization. But it is a gaming route, so the churn is visible. `taxonomy audit`'s state-dwell and transition-count distributions make a flip-flop to re-arm a window a reportable pattern.
- A document that lacks its origin facet — the normal condition of a newly adopted corpus — does not have a window invented for it. Expectation instances against it are skipped with reason `missing-origin` and counted in coverage ([the assurance model](assurance-model.md#no-silent-passes-every-document-is-accounted-for)). The missing required facet is already its own finding, so the absence is loud while the window stays honest.

Four constraints keep expectations honest:

- **Detective only.** An expectation is never blocking. The work may legitimately be in flight, deferred, or abandoned for good reason.
- **A window is required.** An expectation with no time bound is a wish. The window is what makes the finding actionable.
- **An origin is required.** A window that cannot say where it starts is not a window. It is a mood.
- **A rationale is required.** If you cannot say why the participation is expected, it is a convention, not an expectation, and it will generate noise.

The engine reports expectation findings against the *originating* document, because that is where the reader who can act will look.

## The immutable core

A taxonomy package declares a **core**: the semantics that overlays may extend but never remove or redefine.

```yaml
core:
  requires:
    - facet_role: state
    - facet_role: freshness
    - facet_role: scent
    - purpose: rationale
    - purpose: behavior
    - relation_family: succession
      lifecycle_sensitive: true
```

Without this, "the same taxonomy" means nothing. If a consumer may override or remove anything, two consumers of one package can share no structure at all. The publisher then has no answer to "are they still using the method?"

**The core is semantic, not lexical.** It constrains *roles and purposes*, never names or paths. An adopter may rename every shelf, relocate every directory, rewrite every identifier pattern, and replace the lifecycle vocabulary — and still satisfy the core. The condition is that after resolution *some* facet carries the state role, *some* kind serves the `rationale` purpose, and lineage remains expressible and lifecycle-sensitive.

The identifier namespace is the one lexical requirement, and the core does not carry it. `identifier integrity` requires one on every resolved scheme, and no core entry can ask for the same thing. `core.requires` has an identifier form, and that form names a scheme an overlay may not remove. An identifier is minted to travel: it appears in commit messages, code comments, tickets, and agent prompts ([authoring and lifecycle](authoring-and-lifecycle.md#identifiers)). A corpus can rewrite its own documents at any time, and it can never rewrite a ticket that somebody else owns. So a namespace is cheap at minting and unrecoverable later, which is the whole of [departure 7](design-departures.md#7-identifier-namespacing-arrives-late).

The value is the adopter's and no package states it. A package that named a namespace would give one to every corpus that adopts it, and a stand-in such as `repo` names nobody at all. So a package declares none, and the consumer declares one. The consumer states it once for the corpus, as `corpus.namespace` in `.headwater/taxonomy.yml` or as a top-level `namespace` key of the overlay. Where both files state it, the two values must be equal ([HW-DR-0185](../decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md)). The overlay can also state it for one scheme, at `identifier_schemes.<scheme>.namespace`. After the merge, every scheme that states no namespace of its own takes the corpus value, and a scheme that states one keeps it. Of the taxonomy sources, only the adopter's overlay can carry the corpus key. A bundle that carries it is refused, and so is every other published source. The namespace opens the pattern, because a rendered identifier reads outermost part first, as `PROJ-123` and `owner/repo#n` do. [Q25](decisions.md#q25--where-the-namespace-goes-in-an-identifier-and-who-declares-it) is the ruling on both halves.

That is the boundary-object property stated precisely. The form is plastic enough to adapt to local practice, and the core survives every rename, so a common identity holds across sites. Local form is entirely negotiable. Shared meaning is not.

Core satisfaction is checked **after** overlay resolution, against the resolved taxonomy. The check does not forbid particular operations. An overlay is rejected when the *result* fails to satisfy a core requirement. The error names the requirement and the operation that removed its last satisfier. Conformance ([distribution and federation](distribution-and-federation.md)) checks the core, not the whole taxonomy.

**A freshness window is required.** A taxonomy whose core requires the freshness role, as the core of `headwater/standard` does, must keep one facet in that role. That facet must state `stale_after_days`, its staleness policy. The second half holds for every taxonomy that has a facet in the freshness role, because context safety reads it whatever the core says. A package written from nothing, whose core does not require the role, can declare no freshness facet at all. The reason for the rule is that any document can go stale, and the window is the one declaration that says when. A taxonomy with no window would show every document as current for all time. `taxonomy resolve` and `taxonomy validate` refuse a taxonomy that breaks either half, and each refusal cites this paragraph. A team with no review cycle keeps the window and sets a long one, such as 3650 days, in its overlay.

## Mapping between taxonomies

Two divisions with different taxonomies do not need a merged one. They need declared correspondences, and that is a solved problem: SKOS mapping relations.

```yaml
mappings:
  - to: platform/headwater-taxonomy@2.0.0
    kinds:
      decision:     {relation: exactMatch,  target: adr}
      specification:{relation: broadMatch,  target: component_spec}
      runbook:      {relation: closeMatch,  target: operational_procedure}
    facet_values:
      status.current: {relation: exactMatch, target: state.active}
```

Five relations in four glosses, because `broadMatch` and `narrowMatch` are one gloss read in two directions: `exactMatch` (interchangeable in practice), `closeMatch` (interchangeable for retrieval, not for inference), `broadMatch` / `narrowMatch` (one is wider than the other), `relatedMatch` (associated, neither wider nor equivalent).

Mappings are what let a cross-repository aggregator answer "show me every decision in the organization" across taxonomies that share no vocabulary. Whoever needs the correspondence declares them, and they are directional, versioned, and validated. A mapping that names a kind that neither taxonomy has is a finding.

Past a handful of taxonomies, "whoever needs the correspondence" is only ever the aggregator tier. That is the normative topology, not a tendency. Pairwise mappings between fifty independent taxonomies permit 1,225 unordered pairs before direction and versions multiply them. Every pair goes stale on every publisher release. Peers do not map to peers at scale. The aggregator owns the correspondences, because it is the only party that reads them.

A SKOS projection of the resolved taxonomy is staged and unbuilt. [Q13](decisions.md#q13--linkml-and-shacl-as-substrate) orders six emitter targets and puts every one after the second behind a named external consumer. None has asked, so the target parses and reports the consumer it waits on:

```
$ headwater export --format skos --profile default
headwater: nothing was exported
  the `skos` emitter waits on a named external consumer. Q13 stages the six emitters and puts every one after the second behind a consumer who asks for it, and none has. `json` and `jsonschema` ship
```

The target is declared for two reasons. One is interoperability with the knowledge-organization tooling that already exists. The other is a sanity check: a taxonomy that no standard concept-scheme vocabulary can express probably holds something idiosyncratic.

## Kind resolution

Given a document path and its front matter, the engine resolves a kind in four steps:

1. It matches the path against shelf patterns — the most specific wins, and ties are a schema-validation error, not a runtime coin-flip. A whole segment written `{name}` matches any one folder and binds the facet `name` to it. It ranks as a wildcard segment with no literal character, so `docs/decisions/{domain}/**` and `docs/decisions/*/**` tie, and validation refuses the pair. The names `namespace`, `namespace_lower` and `root` are reserved, and they never bind a facet. A first segment written `{root}` is the corpus root, and `taxonomy resolve` writes the root in its place in the lock. So `{root}/proposals/**` matches `docs/proposals/**` under `corpus.root: docs`, and the step matches the filled path ([HW-DR-0146](../decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md)). The order of specificity is as follows ([HW-DR-0150](../decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md)):
   - A segment of a shelf path has one of five forms: a literal segment such as `docs`, a whole-segment `*`, a segment that mixes literal text with `*` or `?` such as `*.md`, a bound segment `{name}`, and `**`, which matches zero or more whole segments. A literal segment is the only form that fixes one path segment. The other three forms of one segment are wildcard segments.
   - First, compare the segments before the first `**`, position by position from the left. Where one pattern has a literal segment and the other has a wildcard segment, or no segment, the literal segment wins. A pattern with no `**` takes all of its segments into this step.
   - Then, if the first step finds no difference, compare the count of literal characters in the whole pattern. A `*`, a `?`, a bound segment and `**` add no character.
   - The first step stops at the first `**` in each pattern. After a `**`, the same index can point to different path segments in the two patterns, so a comparison at that index means nothing. Thus `docs/**/a/**` and `docs/**/b/**` tie, and validation refuses the pair.
   - The first step fixes the order behind a leading wildcard. So `docs/*/specifications/architecture/**` beats `docs/*/specifications/*/technical.md` at the fourth position, as `docs/specifications/architecture/**` beats `docs/specifications/*/technical.md` at the third position. The path `docs/team/specifications/architecture/technical.md` resolves to the `architecture` shelf.
   - The order does not rank segments after a leading `**`. So `**/specifications/architecture/**` and `**/specifications/*/technical.md` tie, and validation refuses the pair.
2. If the shelf is homogeneous, it takes the declared kind.
3. If the shelf is heterogeneous, it reads the discriminator facet. When the document states no discriminator and the shelf declares a `default_kind`, the document takes that kind. A stated value still chooses among the shelf's `kinds`, so the default never stands in for a value that the shelf does not admit. A `default_kind` is one of the shelf's `kinds` and is never abstract, and a homogeneous shelf refuses one, because placement already states its kind. Where the shelf declares no default, a missing value is a finding, and an unrecognized value is a finding on every shelf. The shelf declares the severity of this finding. The rule `shelf.discriminator.unresolved` reports it. No shelf schema has a field for the severity yet, so the engine reports the finding as an error.
4. It applies any path-pattern refinement that the shelf declares (for instance `functional.md` and `technical.md` resolve to different kinds within one component directory).

`headwater explain <path>` prints this derivation — which shelf matched, which rule fired, and the kind's declared purpose. It also prints which facets and sections are consequently required, and which relations are permitted. Classification is never a black box, for a human or an agent.

### Placement is primary; metadata fills the gap

Directory placement carries the primary classification. It is the signal that a reader sees first, and the one that a path glob can act on. Metadata materializes only what placement *cannot* express.

This produces one rule with real teeth: **a homogeneous shelf forbids the discriminator facet.** If the directory already says what a document is, a restatement in front matter creates a second truth that can disagree with the first. The `shelf.placement_is_primary` check enforces the prohibition and does not trust authors to notice.

Heterogeneous shelves carry the inverse risk, named here so that audits watch it. The discriminator is self-asserted, and kind determines every obligation downstream — sections, facets, voice, relations, expectations. An author who types `doc_type: reference` instead of `standard` buys out of the standard's entire contract. No check can cross-examine prose genre unless it crosses the semantic boundary that [the conceptual model](conceptual-model.md) draws.

A `default_kind` changes the cost of the discriminator and not this risk. A shelf of one main kind and a few exception pages states the discriminator on the exception pages only. The main kind keeps its whole contract, because a document that states nothing takes the default kind. An author who states the cheaper kind still buys out of the contract. The audit below counts each document as the kind that it resolves to. [HW-DR-0131](../decisions/0131-a-heterogeneous-shelf-may-declare-a-default-kind.md) records why the default is on a heterogeneous shelf and not an extra kind on a homogeneous one.

The mitigation is structural, not detective. Kinds that share a shelf should not diverge so far in obligation cost that arbitrage pays. `taxonomy audit` reports the discriminator distribution and its drift, so a shelf that quietly migrates toward its cheapest kind is visible.

**A bound facet takes its value from its folder, and it is no exception to this rule.** A shelf path can bind a facet to a folder, as `docs/decisions/{domain}/**` does above. A document on that shelf does not have to state the value. The folder supplies it, and every reader of a facet reads the folder's value: `check`, the query crate, `explain`, `generate` and the JSON export. `headwater explain` prints the step that supplied it. A value that the front matter states and that differs from the folder is an error from `shelf.bound_facet.disagrees`. A shelf can name a bound facet in `overridable`, and then a stated value that differs is the value that every reader reads. Every binding is strict unless the shelf names it there. A stated value that equals the folder is a restatement, and `shelf.placement_is_primary` reports it as a warning with the remedy to remove the line. It is a warning and not an error, so a strict run stays green for an adopter that stated the value under the earlier ruling. [HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md) records the ruling, which reverses the ruling on #2101 that asked every document to state the value. A placeholder inside a segment, such as `ctx-{context}`, is not a binding, and validation refuses it. Validation also refuses a facet bound twice in one path, and a `mutable` facet in any shelf path, as the Permanence canon below states. It refuses a shelf path that binds the discriminator of that shelf. Kind resolution reads the discriminator from the front matter before any folder binding, so the folder can never decide the kind. **This changes how an older taxonomy reads.** Before headwater/standard 4.30.0, a segment that is exactly `{name}` named a folder with that literal name, and now it binds the facet `name`. Where no facet `name` is declared, validation refuses the shelf and says that the segment now binds a facet. Where the facet is declared, a document in a folder literally called `{name}` gets the value `{name}` from its folder. The check reports a stated value that disagrees. Rename the folder and the segment before you adopt that release.

**`root` is a reserved placeholder name, and `{root}` never binds a facet.** Validation refuses a facet named `root` in a package or an overlay, because a shelf path could never bind it, and it refuses a facet named `namespace` or `namespace_lower` for the same reason. `{root:<id>}` is reserved with it, and a shelf path cannot hold that form. The message says to write the literal path in the overlay, or `{root}`. A shelf path whose first segment is `{root}` is read from the corpus root. A path without it is read from the repository root. `{root}` must be the whole first segment, with a segment after it, and validation refuses it anywhere else. The `taxonomy resolve` of a consumer fills it. The lock records the filled path, and a `corpus_roots:` block in the lock records the roots it filled. The block gives the identifier of each root that has one. A change of the corpus root or of an identifier then makes the lock stale. A publisher keeps `{root}` in the package, and validates a copy under the deferred root `ROOT`. Under more than one corpus root, `{root}` stands for each of them. The shelf stays one shelf by name, and the lock writes its `path` as a list, with one path for each root in the order of the declaration. No source writes a list, because the meta-schema admits a string alone. [HW-DR-0146](../decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md) records the form, and [HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md) records its reading under several roots.

**A facet with `value_from: root` takes the identifier of the corpus root of the document as its value.** It is the second place that gives a value, after the folder, and no document states it. Every reader of a facet reads it. So a condition, a projection filter and an export profile can each separate the documents of one root. A stated value gets the same two findings as a bound facet, and no shelf can name the facet in `overridable`. `taxonomy resolve` writes the identifiers and their paths beside the member in the lock. It refuses the facet where no corpus root has an identifier. A publisher has no corpus roots, so the package keeps the member alone. A file under no corpus root gets no value. [HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md) records the rules.

**A `code_path` target of a relation reads `{root}` under one corpus root alone, and `{root:<id>}` under each corpus whose roots have identifiers.** It opens with the placeholder as a shelf path does. The resolver fills it from the corpus roots at check time, so the lock records nothing for it. A target that writes either form anywhere else is unresolved, and so is `{root}` under more than one corpus root. So is an identifier that no root has. `relation.target.unresolved` names the rule, and it lists the identifiers. [HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) records the reading.

**A `code_path` target of a `governance` relation that opens with `{consumer}/` is a pattern for the consumers of the corpus.** A hub publishes rules for code that it does not hold, so the pattern can match nothing in the hub. It then binds with zero entries. The rest of the target is a pattern from the top of each consumer repository, and a rule file states it without the mark. `{root}` has no place after `{consumer}`, and another family of relation refuses the mark. [HW-DR-0210](../decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md) records the form.

**A shelf may declare a comment form, and a file on it that is not Markdown is then a document.** The member is `comment`, and its two values are `hash` (`#`) and `double_dash` (`--`). Such a file carries its front matter in a comment header at the top of the file. The header opens and closes with a `# ---` line, and each line between holds the prefix, one space and YAML. A `hash` header may come after one `#!` line. The code after the header is not Markdown, so no section, link or language rule reads it. A broken header is unreadable, and a file with no header is untyped on its shelf. A file that is not Markdown on a shelf with no comment form, or on two tied shelves, is not a document. A Markdown file on a comment shelf keeps its `---` block. The values are names because an unquoted `#` starts a YAML comment. [HW-DR-0149](../decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md) records the ruling and the form of the header.

## Facet acceptance tests

"Is this a good facet?" is usually settled by taste. Faceted-classification practice supplies actual tests, and the engine applies them.

| Canon | Test | Where checked |
|---|---|---|
| **Relevance** | The facet is read by at least one check, projection, routing rule, or expectation, or it declares the role `carried` | schema |
| **Ascertainability** | Every enum value carries guidance that states when it applies | schema |
| **Permanence** | The facet declares `volatility`. A `mutable` facet may not appear in an identifier, a path, or a shelf pattern | schema |
| **Differentiation** | The facet actually partitions the corpus — a value found on nearly every document distinguishes nothing | corpus |
| **Orthogonality** | No two facets are near-perfectly correlated across the corpus | corpus |

The first three are decidable from the schema alone and run under `headwater taxonomy validate`. The last two require documents to measure against, and they run under `headwater taxonomy audit`, which is advisory by construction. A young corpus will fail differentiation because it is small.

**A facet that only a person reads declares the role `carried`.** A reviewer, a review date and a list of options are examples: a reader needs each one, and no rule acts on any of them. The engine types a carried value against its declaration, so `facet.value.not_of_type`, `facet.value.blank` and `facet.value.not_permitted` read it as they read every facet. The engine exports the value, and no other rule reads it. So a carried facet passes relevance. A carried facet that a declaration reads is refused under the facet canons, at the address that reads it, because the role is then false. On a kind, a read is `require`, `require_when`, `forbid` or `values`, and a condition facet under `sections.require_when`. On a shelf, it is the `discriminator` or a `{name}` in the `path` or `layout`. A relation reads with `inherits` or `invalid_when`, and an expectation with `when`. A projection reads with `filter` or `output`, and an identifier scheme with a `{name}` in its pattern. `optional` on a kind is not a read, because it enforces nothing. Do not list a facet under `optional` only to pass relevance. A package that declares the role raises its engine floor to the first release that accepts it. [HW-DR-0158](../decisions/0158-a-facet-that-only-a-person-reads-declares-the-role-carried-which-claims-nothing-and-which-no-declaration-may-read.md) records the ruling.

Orthogonality is the one that deserves attention. If a document's `shelf` tells you its `doc_type` with near-certainty, one of them does no work. The redundant one drifts from the other. The audit reports correlated facet pairs and does not reject them, because the right fix is a judgment. Sometimes you delete a facet, and sometimes you discover that the shelf split was wrong.

## Abstract kinds

The meta-schema already admitted these, in one clause and with no semantics anywhere. The coverage rule says that every kind is reachable from a shelf, "or it is explicitly marked abstract". Nothing said what an abstract kind was, or what it was for. The [schema-format walkthrough](../evaluations/schema-format-walkthrough.md) found two independent scenarios that need exactly it, so it is defined here.

**An abstract kind is a kind that no document ever is.** It declares what a group of concrete kinds share. A concrete kind names its parent with `is_a`, and inherits from it.

```yaml
kinds:
  governed_document:
    abstract: true
    facets:
      require: [status, status_since, last_verified, summary]
  playbook:
    is_a: governed_document
    purpose: procedure
    lifecycle: standard
    facets:
      require: [owner]                 # added to what the parent already requires
```

Two costs disappear with it, and the walkthrough measured both. To add a kind edits no relation whose endpoint names an abstract kind above it. That endpoint reaches every concrete kind below it. And a change to a shared facet requirement is one edit rather than one edit for each kind.

The rules are deliberately few.

- **A kind names at most one parent, and a parent may name a parent.** Inheritance is a chain and never a lattice. Several parents bring back the contested-value problem that satellite inheritance already had to solve, and no case yet demands them.
- **No document resolves to an abstract kind.** It may never be a shelf's declared kind, and never a discriminator value. [Kind resolution](#kind-resolution) is unchanged, because it resolves to concrete kinds only.
- **Facet and section requirements union down the chain.** A child adds to what its parent requires. A child may never un-require what a parent requires, because that voids the parent's contract for a reader who trusts it. A parent that requires a facet that the child forbids is a validation error. **`facets.forbid` takes away and it adds nothing.** It removes a requirement that an ancestor stated, and it stops the generated value check from making an instance over that kind. No check reports a document that states a facet its kind forbids. An emitter that carried the prohibition as a constraint would therefore reject a document that this engine accepts. **`facets.values` takes values away and it adds none.** One key of it names an enumerated facet, and its list names the values of that facet the kind means. The set a kind admits is the facet's declared list, intersected with the narrowing on the kind. Each kind above it intersects its own narrowing into that set as well. A child that names a value an ancestor excluded voids the parent's contract in the same way an un-require does, and `kind inheritance` refuses it. A kind that narrows nothing admits the whole declared list, and it still generates an instance of the value check. [HW-DR-0066](../decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md) rules why a member on the kind and not a regime family. **`facets.require_when` requires a facet while a condition holds.** One key of it names a facet, and its value maps another facet to the one value that facet must carry. A document owes the facet only where every pair holds on its own front matter, and an absent facet does not hold. A condition on a facet that the chain already requires outright is an un-require wherever the condition misses, and `kind inheritance` refuses it. A child may require outright what a parent requires under a condition, because that adds to the contract. [HW-DR-0119](../decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md) records the member and its first use, `waiting_on` on an obligation record. **`sections.require_when` requires a section while a condition holds.** One key of it names a section heading, and its value is a condition of the same shape. A document owes the section only where every pair holds on its resolved front matter, so a value that a bound folder supplies counts. The contract still lists the section, and `headwater new` writes the heading only where the values it writes meet the condition. A heading can hold a space, so the keys are not overlay addresses, and an overlay replaces the whole map with `override`. [HW-DR-0182](../decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md) records the member. **`provenance.require` names the provenance members a document of the kind owes.** The one member it can name is `evidence_basis`, and the meta-schema refuses any other name. It unions down the chain as `facets.require` does. It is not under `facets`, because the provenance block belongs to the engine and its members are not declared facets. `provenance.member.missing` reads it, and `headwater new` writes no value for it. The discriminator rule below is a shelf rule and a different thing, and a check of its own enforces it.
- **Purpose is required on every concrete kind, and it may arrive by inheritance.** An abstract kind may declare the purpose for its group. A concrete kind with no purpose of its own, under no parent that declares one, fails validation.
- **Endpoints resolve through the chain.** `supersedes: {from: [governed_document]}` permits every concrete kind that has `governed_document` above it.
- **An abstract kind is rigid.** The [rigidity rules](#kinds-are-rigid-states-are-not) apply to it in full. An abstract kind named `draft_document` is as wrong as a concrete one.

**`is_a` is not `subsumes`.** One is a statement about kinds and the other is a statement about documents, and [the conceptual model](conceptual-model.md#two-layers-terminology-and-assertions) holds those layers apart. `is_a` says that every playbook is a governed document, which is a fact about the schema. `subsumes` says that one decision is wider than another, which is a claim that an author makes about two documents. To confuse them lets the TBox leak into the ABox through a naming accident.

The declaration count does not move. `abstract` and `is_a` are attributes on `kinds`, not a new declaration, and an adopter who needs neither meets neither.

## Kinds are rigid; states are not

A kind is a property that a document cannot lose while it is still the same document — a specification stays a specification. A lifecycle state is a phase that every document passes through. Formal-ontology practice calls the first **rigid** and the second **anti-rigid**, and holds that an anti-rigid class may never subsume a rigid one.

The practical rule: **never model lifecycle state as a kind, a shelf, or a directory.** The validator enforces it. The validator rejects a kind whose name collides with a value in the state vocabulary. It also rejects a kind named with a bare phase adjective (`draft`, `pending`, `proposed`, `deprecated`, `legacy`, `temporary`, `obsolete`).

This is the most common taxonomy mistake there is, and it always looks reasonable at the time (`docs/drafts/`, a `deprecated-standard` kind). It is expensive to undo, because it forces a document to change identity as it matures. A name for the underlying principle gives the argument a resolution instead of a stand-off.

## Customization by composition

An adopter never edits a base taxonomy. They declare an overlay:

```yaml
taxonomy: acme-engineering
extends: headwater/standard@2.1.0

override:
  shelves.decisions.path: docs/adr/**            # we call them ADRs
  identifier_schemes.decision_id.pattern: "{namespace}-ADR-{seq:03d}"   # rename at will, the namespace stays outermost
  vocabularies.lifecycle_state:                  # our lifecycle, our names
    - {value: draft,   role: initial}
    - {value: active,  role: live}
    - {value: retired, role: terminal-retained}

add:
  shelves.playbooks:
    path: docs/playbooks/**
    homogeneous: true
    kind: playbook
  kinds.playbook: {purpose: procedure, ...}

remove:
  - shelves.proposals            # we do not do time-boxed proposals
  - relations.refines
```

**An overlay's own `taxonomy` and `extends` keys are unread as well, and for a different reason each.** `taxonomy` restates the composed taxonomy's own name. Nothing in this repository, or in any package it ships, uses the key outside this worked example and one meta-schema fixture. Nothing exists to hold a restatement against. `extends` here names the base an overlay was written against. The base's resolved version is loaded by the time an overlay is read. But every bundle this repository ships already carries a value here that has moved apart from the base underneath it. No rule reports the gap. [Q40](decisions.md#q40--whether-extends-bundle-requires-and-an-overlays-taxonomy-key-are-a-mechanism-or-a-label) rules both keys a label rather than a mechanism. It rules a bundle's own `bundle` and `requires` keys the same way, and it states the reason for each one. [Q67](decisions.md#q67--what-form-composition-between-two-library-entries-takes) narrows that ruling for `requires` alone: the key is the permission that lets one entry address the keys of another.

**An overlay's top-level `namespace` key is read, and it is no operation.** It writes no address and takes no part in confluence. The resolver reads it from the adopter's overlay, or from `corpus.namespace` of the declaration, and from no other source. After the merge, it copies the value into every identifier scheme that states no namespace ([The immutable core](#the-immutable-core) states who can write it). A shelf `path` and a shelf `layout` can write `{namespace}` and `{namespace_lower}`. The resolver writes the corpus namespace in place of `{namespace}`, and its ASCII lower case in place of `{namespace_lower}`. So the lock carries the literal path. So `docs/decisions/{namespace_lower}-*.md` is `docs/decisions/acme-*.md` under `namespace: ACME`, and one overlay text serves each corpus that adopts it. The namespace of an identifier scheme does not reach a shelf, because one shelf can carry kinds of several schemes. So the file name and the identifier can carry two different prefixes, and that is the adopter's choice. The resolver refuses a format specifier on either name, and a namespace that a shelf writes and that cannot be part of one path segment. A corpus that writes either name and declares no corpus namespace is refused, and the refusal names that one line ([#2339](https://github.com/headwater-ai/headwater/issues/2339)).

Note what the lifecycle override does *not* break. The names change completely, the roles survive, and the core is satisfied. If the overlay dropped the `terminal-retained` role entirely, resolution would fail. The failure would not be because a key went missing, but because succession could not retain lineage, which the core requires.

Merge semantics are strict and total:

- **`override`** replaces a value at an addressed path. The path must already exist.
- **`add`** introduces a new key. The key must not already exist.
- **`remove`** deletes a key and everything that depends on it — and the resolver **fails** if a declaration that survives still references the removed key. To remove a shelf that a projection targets is an error at resolve time, not a mystery later. The key must already exist.
- Lists never silently merge. An overlay either replaces a list or uses explicit `add_to` / `remove_from` operations.
- Resolution is **order-independent** for disjoint paths and an **error** for paths in conflict. Two overlays that touch the same path are a conflict to resolve, not a last-writer-wins race.
- Overlay application must be **confluent**: the application of a set of overlays in any legal order yields the same resolved taxonomy. The resolver checks this statically, before it applies anything. A legal order respects each declared dependency between two library entries. An entry may address keys of an entry that it names in `requires`, so the entry that it names comes first ([Q67](decisions.md#q67--what-form-composition-between-two-library-entries-takes)).
- The resolved taxonomy must satisfy the `core`. The resolver checks this last, on the result.

**Every operation asserts a precondition about the base, and a failed precondition is always an error.** `override` needs the path to exist. `add` needs the key to be absent. `remove` needs the key to be present. The symmetry is deliberate. An overlay states what it believes about the base, and an upgrade that falsifies the belief must say so rather than proceed.

The precondition of an `add` is about the addressed key and about nothing above it. A second overlay that already created the mapping above that key does not falsify the belief. The resolver creates the mappings it needs on the way down. To refuse the operation there would put two overlays in an order that the confluence rule below denies them.

**That rule has a second consequence, and an upgrade is where it shows.** A base release that *drops* the declaration above an addressed key falsifies nothing, so the `add` still resolves. It makes the declaration itself: the addressed key, under a name the base removed, and nothing else. Every reader downstream then finds a declaration that no taxonomy declares. So the resolver records each operation that makes what it addresses, and `taxonomy diff` reads the record as the [`addressability`](#versioning-by-measured-compatibility) dimension. The merge rule stands, because the confluence guarantee below needs it, and the record is what ends the silence. `taxonomy validate` states the record and `taxonomy resolve` reports it, and neither refuses one. The record does not separate this case from one where a later overlay declares the key, and no resolved taxonomy depends on that order.

So an upgrade can break an overlay in three ways, and the third is the one that surprises people. A base or bundle release that *adds* a key which the overlay already added is a collision, and the overlay stops resolving ([HW-DR-0147](../decisions/0147-an-overlay-add-that-writes-a-leaf-a-bundle-adds-is-a-collision-and-taxonomy-diff-reports-it-under-addressability.md)). **A collision is always a task for a human, never an automatic promotion to `override`.** The two operations differ in what the consumer inherits. `add` states the whole value. `override` keeps every upstream field that the consumer did not restate, so a silent promotion would import upstream decisions that nobody read.

Confluence is what makes order-independence a guarantee rather than a hope. The resolver builds the set of nodes that each overlay writes, and it checks pairwise commutativity. Two `add` operations commute when no node that one writes lies inside a node that the other writes. An `override` and a `remove` own the whole subtree at their address. So a pair that holds either one, and that reaches one subtree, does not commute. Two `override` operations on one path do not commute either. At resolve time, the resolver rejects any pair that does not commute and that nothing orders. A declared dependency orders a pair, and so does the adopter's overlay, which applies after every bundle. The refusal names both overlays and the contested path.

**The set is the leaves, and the addressed path is the special case of it.** A bundle that declares `kinds.report` and an overlay that writes `kinds.report.identifier` name two paths, and one is a prefix of the other. The two operations meet at no leaf. They write disjoint parts of one mapping, and either order gives one result. A check over the addressed paths alone therefore refuses a pair that commutes. An `add` states a whole value, and the value is where its leaves are.

**A declared dependency narrows the confluence claim, and it does not remove it.** The owner ruled on 2026-09-22 that one library entry may address keys of an entry that it names as a dependency ([Q67](decisions.md#q67--what-form-composition-between-two-library-entries-takes)). So a dependent entry can append with `add_to` to a list that its dependency declares. That write reaches the list that the other entry wrote, and so the two do not commute. The dependency orders the pair instead: the entry that `requires` names applies first. A dependent entry can also add a key under a mapping that its dependency declares. That write sets leaves that the other entry does not set, so the two commute as above, and they need no order. Confluence then holds over every order that respects the declared dependencies. Two entries with no dependency between them still commute only over disjoint leaves, as above. An entry that does not name the other as a dependency cannot address its keys. The permission is for a direct name only: an entry that reaches another through a third has not named it. The resolver reads `requires` for this purpose and for no other. It applies each selected bundle after every bundle that the bundle names. Bundles with no dependency between them apply in name order, so the order of the `bundles:` list does not change the lock ([#1432](https://github.com/headwater-ai/headwater/issues/1432)).

**The adopter's overlay applies after every bundle that the adopter selects, so it may change what those bundles add.** The owner ruled this on 2026-11-22 ([#2022](https://github.com/headwater-ai/headwater/issues/2022)). The resolver applies the adopter's overlay last, whatever its position in the input. So the resolver does not test a pair of the adopter's overlay and a bundle that reach one subtree. This holds for `override`, `remove`, `add_to` and `remove_from`. An `add` of the adopter's overlay is still refused where it sets a leaf that a bundle sets. Two values for one leaf have no answer in any order. The order does not hide a conflict between two bundles: the resolver still refuses two bundles that do not commute, whatever the adopter's overlay writes. The hub layer of an assembly takes the same order and the same exception ([HW-DR-0145](../decisions/0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md)).

Delta-oriented software product lines worked this ground thoroughly, and the requirement is theirs. Without it, a three-tier federation ([distribution and federation](distribution-and-federation.md#federation)) has a resolution order that someone must remember. That is a bug that waits for the day when two tiers are upgraded in the wrong sequence.

The resolver writes the resolved taxonomy to a lock file with a content hash. The engine checks the corpus against the lock, so a resolution result is reproducible and reviewable in a diff.

**Two resolutions are the same result when their canonical text is the same text.** The confluence rule above says that any legal order gives "the same resolved taxonomy", and the lock puts a hash over a file. A mapping records the order that its entries arrived in, so two orders can agree on every declaration and disagree on the text. The resolver removes that difference before the hash sees it. A key that the base declares keeps the position of the base, and a key that an overlay contributes follows it, in sorted order. A scalar is written plain where every character permits it, and double-quoted if not, whatever style its author used.

The identity is the text and not the tree, for a reason that the lock supplies. A reviewer reads the lock in a diff, and review is the moment that a lock exists for. So an identity that a reader cannot compute from the artifact in front of them fails there. An identity over the tree also needs a canonical serialization to hash. There is no third thing to hash, so an identity over the tree is this identity with the artifact concealed.

## The `$`-reference sublanguage

The [shape above](#shape) writes `values: $vocabularies.lifecycle_state`. The overlay above writes `shelves.decisions.path`. [To enable a relation](#the-decision-relation-vocabulary) writes `add: {relations.forbids: $package.optional.forbids}`. [Q2](decisions.md#q2--schema-format) counted those as three uses of one sublanguage, and it gave the sublanguage no grammar. Here is the grammar. The three uses are one path production, read from two places.

```abnf
address   = segment *( "." segment )
reference = "$" root "." address
root      = "vocabularies" / "package"
segment   = 1*( ALPHA / DIGIT / "_" / "-" )
```

**An address names a place, and a reference names a value.** An address is what an overlay operation takes: the key under `add`, `override`, `add_to` and `remove_from`, and each entry of the `remove` list. A reference stands in a value position, and it reads a value that another declaration holds. The enabling line above holds one of each.

**The sigil marks a reference in every position where a literal is also legal, and in no other position.** A facet's `values` takes a list of values or a reference to one, so the two must be distinguishable. The key under `add` takes an address and nothing else, so no sigil has anything to separate it from. That is a rule rather than a convention, and it settles the next surface that needs one.

**The root set is closed, and `package` is a reserved word.** `vocabularies` is a declaration of the taxonomy under resolution. `package` is not a declaration, and it names the publisher's library of defined but unenabled content. No taxonomy may declare a block called `package`. To add a root is a meta-schema change, exactly as [to add a facet role](#the-meta-schema) is.

The rule binds a taxonomy source and binds nothing else. [Distribution and federation](distribution-and-federation.md#publishing) gives a package manifest a `package:` key at its root, and a manifest is a different file with a different root set. So the two are two files, and a file that plays both parts is refused on its first line.

**Quoting is not an escape, so the sublanguage carries one.** Q2 rules that a scalar takes its type from the meta-schema and never from the YAML resolver. So `"$vocabularies.audience"` and `$vocabularies.audience` are one value, and quotation marks cannot hide a sigil. A corpus whose value starts with a dollar sign writes `$$`, which stands for one literal `$`. Outside a position that admits a reference, `$` is an ordinary character. An identifier scheme `pattern` is typed as a string, so `"^DR-[A-Z]{2,6}-[0-9]{4}$"` is a pattern and not a malformed reference.

**A segment holds letters, digits, `_` and `-`.** The refusal of `.` is permanent, because `.` is the separator. A declared key that holds a dot makes an address ambiguous, and the meta-schema refuses to declare one. Every other refusal is provisional, and the hyphen was one of them until [obligations and controls](#the-thirteen-declarations) arrived keyed by an identifier. Q2 settles the direction to guess in. To relax a rule later costs nothing, and this is the first rule to be relaxed. To add one later is a finding against every source that already used the form.

**An address is a sequence of segments and never a string.** Every question the resolver asks of two addresses is a question about their segments. `kinds.playbook` is a textual prefix of `kinds.playbook_step`, and neither address contains the other. A confluence check over text therefore refuses two `add` operations that commute. Disjointness is decidable on segments, and that is what makes the confluence check of [distribution and federation](distribution-and-federation.md#bundles-are-publisher-overlays-in-the-other-direction) a proof rather than a convention.

**A reference resolves last, over the merged tree.** The [overlay above](#customization-by-composition) overrides `vocabularies.lifecycle_state`, and the facet that reads that vocabulary is expected to follow it. An early resolution freezes the base list before any overlay is read, and the override then changes nothing that a check can see. The order is thus: apply every overlay, resolve every reference, validate the result.

**A reference points at a value and never at a second reference.** A chain admits a cycle, and no use needs one. This is the second provisional rule in this section, and it relaxes under the argument that settled the first.

**An address never travels through a reference.** The node that an address names must be in the merged tree before any reference resolves. To address through a reference makes the result depend on an order that the rule above fixes for a different purpose.

**An address into a list is an error, and the grammar cannot catch it.** `0` is a legal key name, so no lexical rule tells an index from a key. The refusal belongs to the meta-schema, which declares the positions that hold a list and needs no merged tree to answer. A list position does not survive an upstream release, and `add_to` and `remove_from` are what a list takes instead.

What `optional` means under the `package` root is not fixed here. [Distribution and federation](distribution-and-federation.md#publishing) declares no such block in the package manifest, and [Open obligations](open-obligations.md) carries the gap. The grammar admits `$package.optional.forbids` under either reading, because the open question is the shape of a package file rather than the shape of a reference.

## The meta-schema

The taxonomy language has a formal schema, published with the engine and versioned with it. `headwater taxonomy validate` checks:

- structural conformance to the meta-schema.
- **reference well-formedness** — every address and every `$`-reference parses under [the sublanguage](#the--reference-sublanguage). A reference names a root from the closed set, and the node it reads is not a second reference. An address names a node that exists, and it reaches no position in a list.
- referential integrity — every referenced vocabulary, regime, kind, facet, and purpose exists. Every relation endpoint is a declared kind or a declared anchor kind. Every name in the `reached_by` list of a scope entry is a declared kind. A reserved shelf placeholder, `{namespace}`, `{namespace_lower}` or `{root}`, reads no facet.
- **anchor integrity** — every anchor kind names exactly one resolver, and no two anchor kinds claim the same resolver namespace. A scope entry's `marker` is one file name. It is not empty, `.` or `..`, it does not open or end with white space, and it holds no `/`, `\`, `*`, `?`, `[` or `{`, because a path or a pattern marks no folder.
- **identifier integrity** — every identifier scheme carries a namespace after resolution, and no two schemes admit the same string, whatever their namespaces. Two namespaces that differ do not keep two schemes apart. `{namespace}-{slug}` under `ZED-SPECIFICATION` and `{namespace}-SPECIFICATION-{slug}` under `ZED` both admit `ZED-SPECIFICATION-scope`. So the engine compares every pair of schemes. This rule requires the namespace and `core` cannot. The identifier form of a core requirement names a scheme rather than a property of one. The engine reads each pattern into its segments and compares the two sets of strings. A `{slug}` stands last, so a pattern is a fixed run of literal and digit positions with an optional free tail. Two such runs meet or they do not, and the answer is a comparison rather than an estimate. So `{namespace}-DR-{seq:04d}` and `{namespace}-DR-{seq:06d}` are disjoint, because no string is four digits and six digits at once. And `{namespace}-SPEC-{slug}` and `{namespace}-SPEC-{seq:04d}` are not, because a free token admits `0042` like any other string. A pattern the engine cannot read is a validation error, because a scheme whose strings are unknown answers no question about a pair. A scheme whose strings another scheme's pattern also matches is a validation error, for the reason that two shelf patterns over one path are.
- coverage — every shelf resolves to at least one kind. Every concrete kind is reachable from at least one shelf. An abstract kind is reachable from none, and says so.
- **kind inheritance** — `is_a` names a declared abstract kind. The chain terminates and holds no cycle. No child un-requires what a parent requires, and no child forbids a facet that a parent requires. A narrowing under `facets.values` names a facet that declares a value set, and it names at least one value. It names no value outside that set. It names no facet that the kind or an ancestor forbids. It names no value that a kind above it excluded. A condition under `facets.require_when` is not empty, and it names a value that its facet declares. Its facet is not required outright or forbidden in the chain, and no second kind in the chain conditions it. A condition under `sections.require_when` is not empty, and it names a value that its facet declares. Its section is not required outright in the chain, and no second kind in the chain conditions it. No two keys of one map name one heading. Section names compare trimmed and in lower case.
- **purpose completeness** — every concrete kind has a purpose, declared or inherited, and every declared purpose is served by at least one concrete kind. No kind writes a blank `write_when`.
- determinism — no two shelf patterns can match the same path ambiguously. A shelf `path` or `layout` that still writes a reserved placeholder after resolution is refused, because the corpus declares no namespace or no consumer resolve filled `{root}`. A facet that takes a reserved name is refused. A facet with `value_from: root` cannot be the discriminator of a shelf. It also cannot be a placeholder in a shelf `path`, a `layout` or an identifier pattern.
- role uniqueness — at most one facet claims each engine-significant role. The role registry is closed and lives here: `state`, `state_entered`, `created`, `freshness`, `scent`, `name`, `former_identifier`. Every `role:` in a taxonomy and every list of "special" facets elsewhere in this specification draws from this line. A role outside it is a validation error. To add a role is a meta-schema change, not a taxonomy change. `name` is the sixth, and a projection asked for it. A projection that writes a heading needs the text of that heading, and it may not read a facet by the name of the facet. A facet name means something in one package and nothing in the next, and a role is what the taxonomy states about a value ([the `headwater generate` contract](../interfaces/headwater-generate.md#what-a-projection-writes-and-why)). `former_identifier` is the seventh. A document whose identifier changed lists its old identifiers in the facet in this role. The identifier index resolves each one to that document ([authoring and lifecycle](authoring-and-lifecycle.md#identifiers)). A facet may also declare `carried`, which is not in the registry and is not engine-significant. It claims nothing, so any number of facets may hold it, and a core may not require it.
- lifecycle soundness — every state machine has an initial state, reaches every state it names, and declares every state it leaves without an exit. Reachability of the *vocabulary* is asked across the family of regimes rather than inside one. A state that no regime reaches is a promise nothing keeps. A state that one regime leaves out is how a kind narrows what it means.
- **relation coherence** — every relation names a valid family. Nucleus–satellite relations name their nucleus. `inherits` names facets that exist on both ends. Only a relation of the `evidence` family declares `evidence_at`. A relation with an `on_target.set_state` names a state that every kind at the `to` end can stand in. This reads the lifecycle regime of each concrete kind the `to` end stands for. A family's default is not contradicted without explicit override.
- **expectation well-formedness** — every participation expectation names a declared relation, or the declared inverse of one, and reachable kinds. The kind that declares the expectation is at the source end of the relation that it names. Each expectation carries a window, a rationale, and an origin role that is required on the kind that declares it.
- **core satisfiability** — the resolved taxonomy satisfies every core requirement.
- **facet canons** — relevance, ascertainability, and permanence hold for every facet (the corpus-measured canons run under `taxonomy audit`), and no declaration reads a facet in the role `carried`. A facet with `value_from: root` has the type `string` and no engine role.
- **kind rigidity** — no kind collides with a lifecycle-state value or is named with a bare phase adjective.
- **edge provenance** — every relation declares a `created_by` from the closed set.
- **attribute well-formedness** — every instance attribute names a value space from the facet set and an owning end. No attribute takes a reference, and no attribute name collides with `to`.
- **warrant integrity** — every `transcription` projection names a declared anchor kind as its pin, and that anchor kind names exactly one resolver. A transcription that writes over an authored path is a projection-target error like any other.
- **context safety** — every agent-facing kind or projection has an applicable size budget, and every facet that carries the freshness role has an applicable staleness policy. That policy is the freshness window, and [the immutable core](#the-immutable-core) says why a taxonomy must state one. An `agent_rules` projection states its budget in the `budget` member, in bytes for one file and in aggregate ([HW-DR-0115](../decisions/0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md)). `taxonomy validate` refuses an `agent_rules` projection that states no `budget`. No declaration marks a kind agent-facing, so no kind owes a budget yet. The regimes that once wrapped these are gone. The mandates are not.
- **overlay confluence** — the overlay set commutes.
- **mapping integrity** — every mapping names kinds and facet values that exist in both taxonomies, with a valid SKOS relation.
- projection targets — every projection writes inside the corpus and does not collide with an authored path. Every shelf path stays inside the repository: a path that is absolute or that climbs above the repository root is refused. The test reads a shelf path or an output that names a corpus root after the root is filled into it. Every path that a language regime lists outside the corpus root stays inside the repository, and one literal path answers to one regime. The consumer declaration holds `corpus.root` to the same test. The lock reader runs the test again on every shelf path and projection output in a lock. These tests read the text of a path. `taxonomy resolve`, the consumer declaration and the lock reader also follow each symbolic link on the literal part of the path. They refuse a path that leads out of the repository through a link, and a link that they cannot follow ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)).

The engine never applies a taxonomy that does not validate. There is no partial-load mode. That sentence governs the taxonomy, not the corpus. A corpus may be legitimately between valid states during a major migration, and the tolerance mechanism is the migration state ([distribution and federation](distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)).

## Versioning by measured compatibility

A taxonomy is a released, semantically versioned package — but the version number is **derived from measured impact**, not chosen from a table of change categories.

The naive model (additive changes are minor, everything else is major) is straightforwardly wrong for a schema that carries semantics. To add an *optional* facet is additive, and it can still change which documents a projection includes. To widen an enum is additive, and a completeness check that passed can then fail. Structural change and semantic consequence are not the same thing, and only one of them matters to a consumer.

So the engine evaluates compatibility along six dimensions. Five of them measure against a real corpus, and the sixth measures against real overlays. The dimension set is the engine's, fixed and identical for every taxonomy. An earlier draft made it a `compatibility` declaration, which every taxonomy would state identically — and a declaration with one legal value declares nothing:

| Dimension | Question |
|---|---|
| `classification` | Does every existing document still resolve to the same kind? |
| `instance_validity` | Does every existing document still validate? |
| `consequence` | Does every check that passed still pass, and every check that failed still fail? |
| `projection` | Does every projection produce identical output? |
| `identifier` | Does every identifier still resolve to the same document? |
| `addressability` | Does every path that an overlay can address still exist and mean the same thing? |

`headwater taxonomy diff <artifact>` runs all six and reports per dimension. The required version bump is a *consequence* of the result: any dimension broken forces a major version. A run in which a dimension did not happen decides nothing about the version. It says so, rather than report that no dimension is broken.

**Three of the six ask a narrower question than the table's wording, and the engine measures the narrower one.** `projection` asks for identical output. Three fields of two projections carry the package, the version and the taxonomy digest of the run that wrote them. Those three are inputs of a run rather than consequences of a taxonomy. So both plans are built under one identity, and the question becomes whether the *taxonomy* moved a projection. `consequence` asks about every check. Two rules of the check layer reach a verdict over the resolved taxonomy and create no instance ([the check layer](check-layer.md#the-five-origins-of-a-check)). A comparison of instances alone is therefore silent about a control that names a mechanism the engine cannot run. So the findings of every rule that creates no instance are compared beside the instances. `addressability` asks whether every path an overlay can address still exists. An `add` that reaches into a key nothing declares creates that key instead, and the engine records the operation. Whether a resolution carries such a record is a property of the consumer's own selection. Two overlays that write leaves near each other commute, and the application order decides which one creates the shared key. So one record can stand on both sides of every diff, and the dimension reports only a record that this release introduces.

**`instance_validity` is the document-grained part of `consequence`, and never a second list of rules.** An instance whose grain is one document reads nothing else, so its verdict states whether that document validates. Every wider grain states something about the corpus between documents. The two dimensions therefore never disagree, because a broken `instance_validity` breaks `consequence` too. The split tells a reader whether the change reached documents or only the graph between them.

**`addressability` is the one dimension whose subject is the schema.** The other five ask what happened to a corpus. This one asks what happened to the surface that an overlay addresses. A rename can leave every document classified, every check unchanged, and every projection identical. It still breaks every consumer overlay that addressed the old path, and all five corpus dimensions report compatible.

**A consumer reads this dimension from one side, and the lock is why.** The question worth asking is whether the candidate drops a declaration that an overlay addresses, and it needs both bases before any overlay applies. The lock holds a *resolved* taxonomy, in which an overlay that put a declaration back is indistinguishable from a base that kept it. So the reading asks instead what each operation does under the candidate. An `add` that creates the declaration it reaches into is reported, whatever the base before it held ([Customization by composition](#customization-by-composition)).

[Distribution and federation](distribution-and-federation.md#upgrading) already reports invalidated overlay entries to the consumer, so half of this existed. What was missing is the half that acts. A report does not force a version bump, and a publisher that measures corpora alone never learns that it broke anyone. Promotion to a dimension fixes both ends. The publisher keeps reference *overlays* beside its reference corpora, and they are cheap to keep.

The publisher and the consumer play different roles here, and both are necessary:

- The **publisher** measures against its own reference corpora and reference overlays, and publishes the result as a compatibility claim attached to the release. That is the best that it can do. It does not have anyone else's documents, and it cannot enumerate every path that a consumer addresses.
- The **consumer** measures against its own corpus before an upgrade. This *verifies* the publisher's claim rather than trusts it. A claim that fails locally is exactly the interesting case. It means that the consumer's corpus uses something that the publisher's reference corpora do not.

A major version ships a **migration payload**: machine-readable steps that declare what moved, what has a new name, and what must be re-stated. One major version ships none: a version that turns a default on and moves no address and no value, as [`headwater/standard` 6.0.0](distribution-and-federation.md#the-migration-payload) does. Its overlay line and the adoption block take the place of the steps. [Distribution and federation](distribution-and-federation.md#the-migration-payload) states the form of a payload, and the split below runs through one step rather than between two lists of them. The steps are split into what the engine can apply mechanically (`headwater taxonomy migrate --apply`) and what needs human or agent judgment (emitted as a task list with the affected documents attached). To adopt a new major version that ships a payload without a run of its migration is a hard failure, not a warning. The lock file records the taxonomy version and the measured compatibility result that each corpus was validated against.

**The payload migrates overlays, not only documents.** Every word of the paragraph above was written for documents. The overlay is the artifact most likely to break, and least likely to have a test. The rename map that the payload already carries is exactly what an overlay rewrite needs. `headwater taxonomy migrate --apply` rewrites overlay addresses from that map, and `overlay_address` is the subject that names one ([distribution and federation](distribution-and-federation.md#the-migration-payload)). `taxonomy diff` prints each `add` collision as a judgment task: the base declaration beside the value the overlay adds, and the file behind each. A consumer reads the two declarations and the two operations that settle them, rather than reconstruct by hand what the publisher already knew.

## Worked example: three taxonomies, one engine

| | Small team | Product suite | Regulated platform |
|---|---|---|---|
| Shelves | `decisions`, `specifications` | + `guides`, `standards`, `proposals`, `evidence` | + `controls`, `audits`, `risk` |
| Purposes | `rationale`, `behavior` | + `procedure`, `constraint` | + `attestation` |
| Lifecycle | `draft` → `current` → `superseded` / `deprecated` | unchanged | + `approved`, with an approver facet |
| Identifiers | decision ids | + requirement ids | + control ids, mapped to an external framework |
| Voice regime | declarative on both kinds | + normative keywords on standards | + mandatory normative keyword usage |
| Relations | the default five | + `verifies`, `implemented_by` | + `mitigates`, `attests`, `forbids`, `does_not_comply_with` |
| Expectations | none | decision → spec, incident → postmortem | + control → audit → attestation |
| Engine changes | none | none | none |

**The first column is derived rather than sketched.** An earlier draft of it gave the small team the `rationale` and `procedure` purposes, no identifiers, and an unconstrained voice. The core requires `behavior`, so `taxonomy validate` rejects that column as written. [Authoring and lifecycle](authoring-and-lifecycle.md#identifiers) also rules that an identifier always carries a namespace, and the base binds the declarative regime to both of its kinds. The column is now the base package of the [first-run walkthrough](../evaluations/default-taxonomy-first-run.md), which derives the smallest legal taxonomy from the core instead of imagining it. Two of the three defects that walkthrough found came from this one cell block, and neither is visible until somebody writes the package out.

The third column is the real test. If a regulated adopter can express control mappings, approval states, and attestation relations with no change to engine code, the model is right. If they cannot, the schema lacks a primitive — and the fix is a new primitive, not a special case.

## Deliberate limits

The taxonomy language is **not** a general programming language. It has no conditionals, no user-defined functions, and no arbitrary expressions. Rules that the taxonomy language cannot express declaratively become **check plugins** with a documented interface (see [the check layer](check-layer.md#the-plugin-interface)). That boundary is defended: the moment that the schema grows an `if`, the drift between declared and actual structure comes back.

The relation family set is **closed**. An adopter may declare any number of relation types, but every one must belong to one of the six families. A taxonomy that needs a seventh family tells us something about the model. That conversation should happen upstream, and an escape hatch should not settle it locally.
