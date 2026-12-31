---
id: HW-SPEC-check-layer
status: current
status_since: 2026-08-02
last_verified: 2026-11-26
summary: What a check is, how a scope constrains it, where it comes from, and what the check layer owes the engine.
doc_type: design_spec
title: "The check layer"
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: [claude-fable-5, claude-opus-5]
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  builds_on: [HW-REG-decisions]
  governs:
    - engine/crates/check/src/voice.rs
    - engine/crates/check/src/link_identifier.rs
    - engine/crates/check/src/reciprocity.rs
    - engine/crates/check/src/target.rs
  cites_evidence:
    - HW-EVAL-graph-export-and-federation
    - HW-EVAL-language-spike-results
    - HW-EVAL-relation-storage
    - HW-EVAL-shacl-worked-example
    - HW-EVAL-the-measurement-layer
    - HW-EVAL-the-serving-boundary
    - HW-EVAL-theoretical-foundations
    - HW-EVAL-warrant-and-adjudication
    - HW-EVAL-what-a-check-can-know
---

# The check layer

[The engine architecture](engine-architecture.md) says that checks are pure functions over the corpus graph. That was sufficient at that level of detail. The LinkML and SHACL evaluations then found where the standards stop. Everything past that line lands here. Thus the check layer needs a design, not only a description.

The signatures below are pseudocode, given as examples. Nothing here depends on the implementation language, which is Rust ([Q1](decisions.md#q1--implementation-language)). Two requirements in this document are what decided that question.

## What a check is

```
check(view: ScopedView, ctx: Context) -> [Finding]
```

**Pure.** No file I/O, no network, no clock, no mutation of the graph. Everything that the check can read arrives through the view. Everything time-dependent arrives through `ctx` as an injected value. That purity is not for its own sake. It makes results cacheable, reproducible, and safe to run in parallel. It is also what the determinism requirement in [the engine architecture](engine-architecture.md) reduces to.

## The five origins of a check

[The engine architecture](engine-architecture.md) sketched three tiers. The correct decomposition is five. It comes from the boundary that the two standards evaluations found, not from guesswork.

| Origin | Comes from | Examples | Exportable as |
|---|---|---|---|
| **Shape** | the TBox, generated | required facet, enum membership, blank value, identifier pattern, cardinality, unknown-facet detection | JSON Schema, and LinkML or SHACL when either emitter arrives |
| **Graph** | relation declarations, generated | reciprocity, endpoint kinds, lifecycle-sensitivity, satellite inheritance, live conflicts, windowed participation expectations | SHACL (via SPARQL), when that emitter arrives |
| **Corpus** | declarations that need many documents | facet orthogonality, continuity distribution, scent distinctiveness | — |
| **Document** | regimes, applied to the prose of the document | voice, section contract, normative language, size budgets, prose-link resolution | — |
| **Plugin** | adopter code | anything organization-specific | — |

This table settles three things.

**Shape and Graph checks are generated, not written.** A new facet or relation in the taxonomy produces its checks with no code. That is the full point of taxonomy-as-data. It is also where most of the check count lives. The other three origins are why a native engine exists at all, because LinkML and SHACL cannot express a check of any of them.

**Document checks are the ones that no graph standard can reach**, because the body is not in the graph. That is the finding from the [SHACL instance-data evaluation](../evaluations/shacl-worked-example.md#does-this-help-with-the-actual-documents). Not by coincidence, they are also the checks that need source positions.

One example in that row asks for more than the row supplies. Prose-link resolution is two questions, and the row states one scope for both. Neither question is a fact about the body that wrote the link. **Both rules are corpus-scoped, and the row is wrong about both.**

Whether the path names a file that exists is a fact about the corpus. A rename touches no byte of the document that cited it, so `link.path.unresolved` is corpus-scoped. Whether the fragment names a heading is a fact about the document the link points at. That document is another one as often as it is the citer, so `link.fragment.unresolved` is corpus-scoped too. It read the near half alone for two editions, at Document grain. A renamed heading then broke every citation from outside the file in silence.

The near half could not stay where it was. A document-scoped rule that read the target documents must name them in its read set. Without that, a rename in a target leaves a cached pass standing. The read set is also what routes a rule to a document for the coverage account. So each target named there would count as a document this rule checked. One grain answers both halves and miscounts neither.

**A summary is prose, and the row hid it for two editions.** A facet in the `scent` role carries a sentence about the document, and `headwater generate` publishes that sentence verbatim onto a shelf index. So the row held the most-read line of a document to nothing.

The population of a lexical rule is the body and the facet the shape puts in the `scent` role. A role rather than a name, because `summary` is this repository's spelling of it and an adopter picks another. Three rules read it: `language.controlled.not_met`, `language.retired_term.used` and `voice.forbidden_construction`. A corpus that declares no facet in that role loses nothing, because all three then read the body alone. The first two leave out the heading of each section that the kind requires, because the taxonomy wrote that text ([the taxonomy model](taxonomy-model.md#a-heading-that-the-contract-requires-is-not-read-for-its-words)).

Every other role stays out, and a role is either prose or a label. A facet in the `name` role is a title that a reader scans, and it holds no verb. A sentence-length rule over a title reports a defect whose only repair is a rename. To hold a title to half the rules puts a third category between prose and label that nothing declares. A corpus that writes a sentence into a `name` facet reopens this, and this one does not.

A finding in the `scent` facet carries no patch. `check --fix` can replace the value of a declared facet, and the two lexical rules do not offer that replacement yet, which [HW-OBL-0103](../obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md) records. The remediation names the correction and a person writes it.

**An origin is not a scope.** The origin says which part of the taxonomy a rule comes from, and the scope says what one instance of it covers. `identifier.claimed_twice` is Graph-origin, because the identifier index reports the collision, and it is corpus-scoped, because nothing smaller holds both claimants.

**`exportable_as` is machine-checkable.** The emitted shapes are generated from exactly the checks that declare a target, and the next section states the rules that keep the claim honest. The last column above states what an origin can reach, and the declaration is per rule. Two rules declare a target today, `facet.required.missing` and `facet.value.not_permitted`, and both name `jsonschema`. A differential test established each one.

### `exportable_as` is a set with a partition rule

A check declares the emitter targets that it exports to. The value is a **set** rather than one format, and `none` is legal and common. A check exportable to SHACL need not be exportable to JSON Schema.

Three rules make the declared subset of [Q13](decisions.md#q13--linkml-and-shacl-as-substrate) true rather than intended.

**The two lists partition the registry.** The engine generates the exported set and the unexported set from one check registry. Neither list is authored, so neither can drift from the other, and no check falls into both or into neither.

**A target needs equivalence, not resemblance.** A check may name a target only when the emitted constraint catches exactly what the native check catches, over the exported graph. A differential test establishes that. A stock validator runs over the projection, and its finding set for that check matches the engine's over the fixture corpus. A partial translation is declared unexported. A claim of coverage that is partly true is worse than a claim of none, because a consumer cannot see the difference.

**A construct that entails rather than checks is out, and a loss set is the wrong place for it.** A target language sometimes holds a construct that looks like a Headwater constraint and acts as an inference rule. `owl:minCardinality` reads as a requirement, and a reasoner meets it with a value that it invents rather than a finding. `rdfs:range` reads as an endpoint permission, and it retypes whatever stands in that position. Each one fails the equivalence bar above, so no conformant emitter carries either. The general rule is what that bar leaves unsaid. **An emitter omits a construct whose meaning inverts, and a loss set never declares one.** A loss set records what an export dropped, and a reader of one expects less coverage rather than a wrong answer ([evaluation](../evaluations/owl-skos-worked-example.md)).

**The declaration travels with the artifact.** An export carries its own coverage statement, so a consumer who copies the export copies the statement too. A statement that lives beside the artifact arrives separately, or not at all.

That last rule follows practice rather than invention. An OGC API implementation serves the conformance classes that it supports, and a listed class obliges the whole capability behind it. Headwater owes one thing more, because its check registry comes from an adopter's taxonomy rather than from a published universe. An outside reader cannot compute the complement, so the export states both halves ([evaluation](../evaluations/graph-export-and-federation.md)).

The differential is a test rather than a rule, and it lives at `engine/crates/generate/tests/differential.rs`. It runs a stock JSON Schema validator over the emitted schema. It compares the result with the finding set of this engine, document for document. The corpus that it reads breaks each claimed family on purpose. Two empty sets agree over every emitter, so a differential over a corpus that violates nothing establishes nothing.

That test took two constructs out of the JSON Schema emitter. Each one arrived with an inverted meaning, which the third rule above refuses. A kind that forbids a facet became `not`, and no check reports a document that states a forbidden facet. A facet with a declared value set became a bare `enum`, and the check declines a value that it cannot read as a scalar. Each construct rejected a document that this engine accepts. The first one is gone and the loss set records the drop. The second one now carries a guard that admits what the check admits.

## Scope — the declaration everything else rests on

Every check declares what it needs to see.

```
Scope =
  | Document                 // one document: front matter and body
  | Edge                     // one relation instance and both endpoints
  | Neighbourhood(depth)     // a node and its n-hop neighbours
  | Corpus                   // everything
  | Taxonomy                 // the resolved taxonomy, and no document at all

  + needs_body:    bool
  + needs_phase_a: bool      // what phase A could not make of this document
  + needs_clock:   bool
  + needs_prior:   bool      // change-scoped only: the prior committed version
  + needs_declarer_prior: bool  // edge grain: the declarer's prior version; runs, unhanded, with no change
  + needs_claims:  bool      // corpus grain: the identifier claim store beside the corpus
  + needs_observations: bool  // edge grain: the committed observation snapshot
  + needs_end_neighbours: bool  // edge grain: the documents one relation away from either end that the rule selects
```

Scope gives four things. The fourth makes the other three trustworthy.

**1. Change-scoped evaluation.** From a diff, the engine computes exactly which check instances are invalidated. `Document` checks re-run for changed files. `Edge` checks re-run for every edge *incident to* a changed file — in both directions. An `Edge` check that declares `needs_end_neighbours` also re-runs when a document that it selects one relation away from either end changes, arrives or goes away. `relation.pair.invalid` declares it, because a current document that overrides one end of a held pair and links the other end settles the pair (#1541).

That last clause is the subgraph problem that the SHACL evaluation surfaced. The scope declaration is what solves it. An edit to document A that adds `supersedes B` invalidates the reciprocity instance on that edge. This holds whichever endpoint the check reports against, because the edge is the unit, not the file. No guesswork from the diff is necessary.

The unit needs an identity, and [Q4](decisions.md#q4--relation-storage) supplies it. An edge is the source identifier, the relation name, and the normalized target. Where the `id` of a document at one end is blank, the path of that document stands in for its identifier. Position in a list is not part of it, so a reordered front-matter block invalidates nothing. A moved file invalidates nothing either, because a target is an identifier and never a path. The one exception is a moved file with a blank `id`, because its edges hold its path. An edge that carries instance attributes hashes them into its cache key. An attribute that only one end declares still belongs to the edge rather than to that end.

**2. Sound cache keys.** A result is keyed on a hash of exactly the inputs in scope, plus the taxonomy lock hash, the check's version, and any injected values. Nothing outside the scope can affect the result, so nothing outside it needs to be in the key.

**3. Parallelism, with visible serialization points.** `Document` and `Edge` checks are embarrassingly parallel. `Corpus` checks are the barriers. Because scope is declared, their count is a number that you can read, not a property that you discover under load.

**4. Enforcement, which is what makes the rest honest.** The view exposes *only* what the scope declared. A `Document`-scoped check physically cannot read a sibling. So a scope declaration cannot quietly rot into a lie. A scope that is declared but not enforced would silently corrupt every cache key derived from it. The enforcement is the feature, and the declaration alone would be a comment.

### The declaration is a type, not a returned value

The [Q1 spike](../evaluations/language-spike-results.md) tested point 4 and changed it. The `scope()` signature above is the wrong shape, for a reason that applies to any implementation language.

A scope that a check *returns* is a second fact beside the argument it receives. Nothing connects them, so a check can declare `Document` and still be handed a view that reads the corpus. The declaration is then a comment again, which is the failure that point 4 exists to prevent.

One trait per scope removes the second fact. A check that wants to compare siblings must implement the corpus-scoped trait, which is the only way to receive a corpus view. That trait also registers the check where the runner already keys the cache on the whole corpus. The declared scope and the argument type are one fact. `Scope` stays as a value for reporting and for cache keys, derived from the trait and never supplied by the implementer.

The same reasoning binds the plugin interface below. `scope()` there is a method a third party implements, so it is a claim the host would have to trust. As a type it is a claim the host cannot be given.

### The read set, and what a merge does to a verdict

Point 2 above gives a cache key. The same set has a second use, and it is the one that [the assurance model](assurance-model.md#a-verdict-is-about-one-state-of-the-corpus) needs to make a verdict honest under merge.

The set is the view's and never the check's. The runner records what it handed an instance. So a check cannot report that it read less than it received, and the section above is what makes the record true. The **read set** of a run is the union of the in-scope inputs that produced its results. That is the content hash of every document and edge that an instance read. It also holds the taxonomy lock hash, the check versions, and the injected values. Every run already computes it, one instance at a time. The key is a hash of exactly those inputs, and a key that omits one is a correctness bug. What is new is that the run reports the union beside its coverage numbers.

**A gate reads the published set and the tree in front of it, and nothing else.** For each input the set lists, the gate hashes the file at that path in that tree. A listed hash that stands carries the verdict about that input. A hash that moved voids the verdict, and so does a listed path that the tree does not hold. A listed path that resolves outside the repository root, for example through a symlink, counts as a path that the tree does not hold. The taxonomy lock is the one component that is not a document, and a lock that moved voids every result at once. `headwater gate --read-set <path>` is the verb, and it exits non-zero on a verdict that does not carry.

That statement is the whole test, and it decides three things.

**1. The test is a comparison over listed inputs rather than a diff of two trees.** A diff reads two trees, so it sees the file that a merge added. A diff also needs the content of both trees, and a run reports only a digest of the tree that it evaluated ([HW-OBL-0028](../obligations/0028-a-run-cannot-report-the-corpus-tree-because-nothing-computes.md)). The comparison needs neither a tree nor a run, so it costs one hash for each listed input. What that economy buys and what it cannot buy is decision 3.

**2. The clock voids a verdict, and a tree is not the whole subject of one.** A verdict is about one state of the corpus **and one day**. A rule that reads the injected clock is named on a `windowed` line of the artifact. A gate asked about another day voids those rules, and no tree change is needed for that. An adoption task, a suppression and an `allow:` entry each hold through a date. The runner applies that date after the cache, so no rule reads the clock for it. The artifact names each one on an `expires` line. A gate asked about a day on which such an allowance is in another state voids the verdict and names the allowance. A run that reads no clock and no expiry is about a tree alone, so the day decides nothing about it.

**A change voids a verdict too, and no line of the artifact names one.** A rule that reads the version a document stood at before a change decides about a tree, a day and a change. The artifact lists corpus paths, and a change is not one. So each such rule is named on a `change-scoped` line, and a gate refuses its verdict the way it refuses a barrier. A full-corpus run skips every instance of such a rule, so it publishes no line of that kind at all.

**3. Membership of the census is an input, and a list of members carries no membership.** A read set is a list of paths and hashes, and a hash is a fact about one member. The list records what a run read. It never records that those were all the documents there were. A document that a merge adds is therefore on no list, it moves no hash, and the comparison cannot see it. Two consequences follow and they are different sizes.

The small one is that a verdict about a listed document is worth what it looks worth. The bytes are there to compare, and the gate decides it.

The large one is that a document a merge adds generates instances that no earlier run held. So a gate reports the reach of its own answer, on a carrying verdict as well as on a voided one. It never reports that a corpus is green. That sentence is in the output of the verb rather than in this file alone. A reader of a green line does not open a specification first.

This is where the design gets something free that a database has to add. A serializable database tracks read sets at run time to detect write skew. Git detects nothing of the kind, because it holds no read set at all. Scope enforcement built ours for a different purpose ([HW-EVAL-theoretical-foundations §F.6](../evaluations/theoretical-foundations.md#f6-write-skew-names-the-anomaly-and-read-sets-detect-it)).

**Corpus-scoped checks are the barriers, and this is where decision 3 consumes the answer.** A corpus-scoped instance decides its verdict from the extent of the census rather than from the contents of any member of it. `identifier.claimed_twice` fires on the presence of a second claimant, so its verdict rests on the absence of a document. A list of members states no extent, so no comparison over one rescues such a verdict. `lifecycle.deletion.not_permitted` is the second barrier. It decides from an extent the census does not hold: the paths a change named and this corpus has no row at. `identifier.claim.missing` and `identifier.claim.stale` are the third and the fourth. Each one decides from an extent that lies outside the corpus root: the files of the identifier claim store. The read set names those files as one input with a digest over its whole listing. `link.path.unresolved` is the fifth. It decides from the extent of the tree rather than from any document. A prose link is dead when no file stands at the path it names. The document that wrote the link is unchanged on the day it dies. `link.identifier.mismatch` is the sixth, for the same reason. The identifier of the document that a link reaches can change while the document that wrote the link does not. `link.fragment.unresolved` is the seventh. It decides from the headings of the document that a link points at, and that document is often not the one that wrote the link. The artifact names each barrier on a `barrier` line, and a gate voids every one of them whatever the listed hashes did. Those lines are the full list. This paragraph names the seven that `headwater check --read-set` printed on 2026-10-01. Their count is the work that every merge repeats, and it is readable from the declarations rather than discovered under load.

The construction that this costs is small enough to state. One branch adds a document that mints an identifier, and a second branch adds a different document that mints the same one. Each branch holds one claimant, so each branch is valid. The merge holds two claimants and is invalid. Neither read set lists the document that the other branch added, so every listed hash stands. A gate that read the listed hashes alone would report that both verdicts survive, and the `barrier` line is what stops it.

**Over this corpus, a gate never saves a full re-run.** [HW-OBL-0017](../obligations/0017-publishing-the-read-set-skips-a-re-run-on-two-of-the-eighteen.md) measured the claim over the 58 merge commits of `main`, and 18 of them carry a window. Over listed inputs alone, a gate carries the verdict on 2 of those 18. Every run over this corpus publishes a `barrier` line, and a barrier voids the whole answer. So the fraction for this corpus is zero, and one barrier is enough for that. Without a barrier, the reach of the rule set decides the fraction, and not the size of the corpus. Two Shape rules generate over every kind, so the read set holds every classified document and excludes almost nothing. A gate saves a full re-run only where the artifact names no barrier, and it saves one seldom where a rule generates over every kind.

**An external anchor is in no read set, so a key over one names what a resolver said.** A read set is a list of corpus paths, and an anchor names a target that is not one. The identity of an edge does not move when the target of its anchor does. A path anchor normalizes to the text that its author wrote, and an unbound target falls back to the same text. A key that held the identity alone would serve a verdict across the deletion of the file that the anchor names ([HW-OBL-0117](../obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md)). So the key of an edge instance names the binding that the resolver returned, beside the identity of the edge. The same clause applies to a corpus instance that reads prose links. A link target that is not a document of the corpus is in no read set. So the key of that instance names the binding of each link.

**The published artifact names no anchor, so a gate decides nothing about one.** It holds one line for each document that a run read, and the answer of a resolver is not a document. A comparison over listed hashes therefore cannot see the target of an anchor leave the tree. Every run over this corpus publishes a barrier line, and a barrier voids the whole answer before it reaches that limit. A gate that answered for one rule at a time would reach it, and [HW-OBL-0118](../obligations/0118-the-published-read-set-names-no-anchor-so-a-gate-decides-nothing-about-one.md) records the gap.

**The invalidation test fails toward re-running.** A false invalidation costs one run. A false survival ships an invalid corpus with a green report. That asymmetry decides every doubtful case, and it is the same rule that [principle 7](vision-and-scope.md#design-principles) gives an exporter.

## Temporal inputs: the clock and the prior version

Two inputs are about time. Both are injected, never fetched.

**The clock** (`needs_clock`) is a bound value. Windowed participation expectations read a declared origin date from the document ([the taxonomy model](taxonomy-model.md#participation-expectations)) and compare it against `ctx.now`. There is no history walk and no search of the repository history. Two opt-in rules read the same value. `freshness.window.exceeded` compares the freshness date of a document with its declared window. `facet.date.future` reports a date after the run. The date is one UTC day. A rule that reads it declares `needs_clock`, and that declaration puts the date in the cache key. So a cached run and a `--no-cache` run agree at one date, and a new day evaluates only the rules that declare it. Time alone fails a strict run only where the team wrote an expiry date, an error severity on a window, or a blocking posture. [HW-DR-0161](../decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md) is the contract of every rule that reads the date.

**The prior version** (`needs_prior`) is the input that transition legality requires and that the earlier draft silently lacked. An illegal lifecycle transition is invisible in the current graph, because one `status` value cannot say how it was reached. A document-scoped check that declares `needs_prior` receives the committed version of the changed document that stood before the change. The content hash of that version joins the cache key like any other input. A corpus-scoped check that declares it receives the paths the change named that no row of the census holds. It receives the version of each one as well, and those versions join its read set, where every input of this engine already keys. Where a version did not parse, the check receives the path and the reason. Those bytes join the read set where the path may name a document. It also receives the committed version of each changed document that a row holds. The read set already names each of those paths at its current digest. So the digests of the committed versions join the key on a line of their own. Two rules read it. `lifecycle.deletion.not_permitted` reads it because a document that the change deleted has no row to instantiate over. Where the deleted version did not parse, it cannot read the state, so it reports a skip that names the path and never a refusal. `relation.scope.ungoverned` reads the paths that the change adds, because a source file has no row either. Each added path joins the read set with a digest over the manifest line that names it. So a cached verdict does not survive a later change that adds a file. It also reads the prior version of each document the change carries. That finds a file whose last governance edge the change removed. The prior version is available **only in change-scoped evaluation**, because the diff is what supplies it. The caller supplies it as a manifest. That manifest names each document the change carries, and for each one a file that holds the bytes which stood before it. `headwater check --change` reads that manifest. This engine runs no version control command, and it opens no file that the manifest does not name. One case is outside that boundary: a tier whose `harvests` entry reads a corpus live. Its load asks git for the top level of the work tree, and its check reads the sibling corpus, as [the live harvest reading](#inputs-beside-the-corpus) states. A second case is a `code_path` pattern that opens with `**/`. Its resolver asks git one time for the files the index tracks, and only where such a pattern is written ([HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)). A cached verdict stays sound, because the sorted matched set is in the key. So a `git add` that changes the set changes the key. In a full-corpus run, instances of such a check are counted and reported as skipped, with the reason `change-scoped-only` — visible, never silent ([the assurance model](assurance-model.md#no-silent-passes-every-document-is-accounted-for)).

**The declarer's prior version** (`needs_declarer_prior`) is the input at edge grain. An edge-scoped check that declares it receives the prior version of the document that declared the edge. It also receives three statements of the change. Does a `verified` line name that document? Does the change name the target of the edge? Does a `verified` line name the edge itself? Unlike `needs_prior`, an instance of such a check **does not skip** in a run with no change. It runs, it receives no prior version, and its cache key says so. The rule reads the input to decide what it may offer, and never whether it may decide at all. Two rules read it. `relation.target.suspect` offers a `verified_revision` stamp only where the change states a re-reading of the edge. A re-verified document is not enough: the change must also name the target of the edge, or a `verified` line must name the edge. `relation.source.body_changed` compares the body digest of the prior version with the body digest now. It reports a reading stamp whose document changed its body and whose re-reading the change does not state ([the `headwater check` contract](../interfaces/headwater-check.md)). The two rules share one test of a stated re-reading, so they cannot disagree about it.

**"Prior" is anchored, not assumed.** The prior version is the document as it stands on the branch where the change lands. That is the merge-base version for a proposed change, and the committed `HEAD` version for a working-tree hook. It is never an intermediate commit inside the incoming branch. A branch lands on the mainline as one state movement, whatever route it took internally, so intermediate flips are invisible by construction, not by accident. Two consequences are stated here so that nobody must discover them:

- **Legality is path-reachability, not edge membership.** A compound movement (`draft` at the merge-base, `superseded` in the result, via `current` inside the branch) is legal if and only if a path between the two states exists in the declared machine. A check of single-edge membership against the merge-base would reject movements that the machine permits.
- **Hook and CI can disagree only when the mainline moved** between the run of the hook and the merge. That is the ordinary race that every merge check has. The evaluation that counts is the one against the final merge-base, and that evaluation is deterministic: same merge-base, same incoming tree, same verdict.

That is a deliberately reduced guarantee, stated rather than implied. Transitions are verified when they land, and they are not re-derived from history later. Git history is not a check input. Vendoring and squash merges destroy it, and a guarantee that depends on a search of repository history is not a guarantee.

**A change reaches this engine as a named set of inputs, and never as a second tree.** The prior version above is the one exception, and the change that supplies it also bounds its scope. Three components enact the general rule. `headwater gate --read-set` decides a verdict by [a comparison over listed inputs](#the-read-set-and-what-a-merge-does-to-a-verdict) rather than by a diff of two trees. `headwater probe stale` decides whether a change voided a recorded result. It recomposes a digest over a named set of documents to do it. `taxonomy audit` reports the standing `asserted` population rather than the promotions per change that [authoring and lifecycle](authoring-and-lifecycle.md#promotion-is-one-human-one-document-one-diff) once assigned to it. That verb reads one working tree, so it reaches no prior version. A count of promotions in one change is `warrant.promoted`, which declares `needs_prior` and reads the manifest a caller named. The caller names the set in each case, so the injection has an author. A verb that walked history would be the first component here to read a tree that no caller named. [`headwater change`](../interfaces/headwater-change.md) is that verb. The rule above holds for `check`, `gate --read-set` and `probe stale`. Each reads only the inputs a caller supplied. None of them runs a version control command, except for the two cases that the paragraph on the prior version names. That invariant is unchanged. What it decides is *who* may supply the input, and not whether any verb of this binary may run one. `headwater change` runs `git diff`, `git show` and `git ls-files` to build the manifest `.githooks/change-manifest` runs the same three commands to build. It is a producer outside the check, gate and probe loop this paragraph describes, and not a component of that loop. [HW-DR-0072](../decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) rules that this shape of git plumbing is legal where the binary cannot grant itself consent of the clone. It names the gap this verb closes.

## Inputs beside the corpus

Four more inputs are not about time, and no document digest covers any of them. The claim store and the observation snapshot are files outside the census. The agent rule measurement and the governed scope reading are values that the caller computes. All four are injected, never fetched.

**The claim store** (`needs_claims`) is an input at corpus grain. A corpus-scoped check that declares it receives the identifier claim store at `.headwater/ids` ([HW-DR-0054](../decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md) states what the store is). The store lives beside the corpus, and no census row covers it. So the flag joins the cache key, and a digest over the canonical listing of the store joins the read set. An absent store is an empty store and not a missing input. Unlike `needs_prior`, an instance of such a check therefore runs in every run and never skips. `identifier.claim.missing`, `identifier.claim.stale` and `link.path.unresolved` are the three rules that read it. The third reads it to prove a folder move.

**The observation snapshot** (`needs_observations`) is an input at edge grain. An edge-scoped check that declares it receives the committed observation snapshot. The snapshot is neither endpoint of the edge, so no endpoint digest moves when only the snapshot changes. The flag joins the cache key, and the digest of the snapshot joins the read set. [#937](https://github.com/headwater-ai/headwater/issues/937) found the failure that this prevents. A rule read the snapshot from its own field. The engine then cached its verdict against a key that could not see an edit to that file. `relation.target.verification.suspect` is the one rule that reads it.

**The agent rule measurement** is an input at taxonomy grain. The caller measures each rule file that an `agent_rules` projection would write against the byte budget of that projection. It uses the function that `headwater generate` prunes with. It injects the result, because the generator depends on this layer and this layer cannot call it. `projection.budget.exceeded` is the one rule that reads it. It creates no instance and writes no cache entry. Its inputs are the source documents, which the census already covers, and the lock, which keys the cache.

**The governed scope reading** is an input at taxonomy grain. The caller reads each governed scope pattern against the tree beside the taxonomy. It uses the function that `headwater taxonomy validate` uses, and it passes nothing as ignored, because this loop asks git for no ignore rule. A pattern that opens with `**/` is read over the files git tracks, as the resolver reads every such pattern. It injects the result: each pattern that matches no entry, or the notice that no tree stands beside the taxonomy. `headwater taxonomy diff` injects a reading for each side, against one tree. Two rules read it. `relation.scope.unmatched` reports each pattern that matches no entry. `language.outside_root.refused` reads only the notice: where no tree stands, it does not report a path outside the corpus root that matches no file. Neither rule creates an instance or writes a cache entry. The reading adds nothing to the read set, because a walk of the tree is not a list of files that a gate can hash.

**The citation reading** is a part of the graph and not an injected input. The graph build walks each citation scope, which is a scope on an anchor kind whose resolver is `comment-scan`. It keeps each minted identifier that a comment of a file there cites ([HW-DR-0122](../decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)). `relation.citation.undeclared` reads the pairs. The bytes of those files are outside the corpus, and no read set holds them. So the rule creates no instance and writes no cache entry. The build reads the citations again on every run, so a warm run sees a citation that was added after the cache was written.

**The governed scope reach** is a part of the graph too. The graph build binds each entry of `anchors.<kind>.scope` to the files it admits, with the `marker` of the entry ([HW-DR-0175](../decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md)). `relation.scope.unreached` reads that reach against the `governance` edges of the graph, and it runs only where a control names it. It reads the per-file test and the unit of a file that `relation.scope.ungoverned` reads. So the two rules agree on what an edge reaches. The files of the scope are outside the corpus, and no read set holds them. So the rule creates no instance and writes no cache entry, and a warm run reads the reach again.

**The live harvest reading** is not an injected input either. A `harvests` entry can name a corpus in the same repository ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). The caller passes each such entry with a function that loads that corpus and derives the export that the entry names. The check run calls the function once, and no verb that runs no check calls it. `harvest.live.unread`, `harvest.live.cycle` and `harvest.live.outside_export` read the result. The bytes of the sibling corpus are outside this corpus, and no digest in the read set covers them. So the three rules create no instance and write no cache entry, and each entry joins the read set with no digest. A gate therefore carries no verdict across a live entry.

**The corpora of the repository** are not an injected input either. The caller searches the git work tree for every corpus and passes what it found ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). `corpus.identifier.clash` and `corpus.search.unread` read the result, and `harvest.pin.schemes_unstated` reads the pinned exports that the caller already read. No instance reads those files, so the three rules create no instance and write no cache entry. The lock of each other corpus and the repository file join the read set with the digest of their bytes. The set of found paths joins it as one input. A gate hashes each one again from the git top level. So a gate carries a verdict across a repository in which no corpus moved, and it voids the verdict when one did.

**The caller digests a pinned export in LF form** when its bytes are text. So a CRLF checkout of an export reads under the pin that `headwater export` printed. A pin in the earlier form, the digest of the bytes as they stand, also reads, and `harvest.pin.unread` reports it at `Info` ([#2305](https://github.com/headwater-ai/headwater/issues/2305)).

The corpus-scoped view carries four more `NEEDS_` constants that are not `Scope` flags. The [Checks and cache](../subsystems/checks-and-cache.md#the-four-corpus-view-constants-that-are-not-scope-flags) spec says which of them join the cache key.

## Instances, and why coverage needs them

A check is a template. The engine instantiates it for each target. For example, `facet_required` is not one check but 412 instances. Findings, cache entries, and timings all attach to instances.

Coverage accounting ([the assurance model](assurance-model.md#no-silent-passes-every-document-is-accounted-for)) then comes directly from this, with no added mechanism. Each run records, per document, which instances were created, which ran, which were served from cache, and which were skipped with a reason. **A document with zero instances is a finding.** It means that a shelf pattern is wrong or that a file is misplaced. Both facts are good to know.

**Coverage counts routing rather than reading.** The engine generates an instance over its targets: one document, or both endpoints of one edge. A corpus-scoped instance has one target and that target is the corpus, so it counts against no document, whatever it read. The alternative deletes the rule above. Such an instance reads every document. A report that counted reading would call every document checked, and the first corpus-scoped rule would make the finding unreachable. The instance count would rise and the finding count would fall, which reads in every report as an improvement. A corpus-scoped instance can also read a path that is on no row at all, and the coverage block names each one. `lifecycle.deletion.not_permitted` reads the version of a document that left, so its reading is outside the denominator by construction rather than by defect.

## Two phases, and why the order matters

**Phase A — classify and build.** The engine parses every file, resolves its kind, builds edges, and indexes identifiers. Failures here are structural findings: an unparseable file, an unclassifiable path, a dangling edge, an ambiguous shelf match.

**Phase B — check.** All the checks above run over the graph that Phase A produced.

Phase A emits a **census**: every file under the corpus root and what became of it. The coverage report in Phase B is computed against that census, not against the set of documents that classified successfully.

That order is the direct answer to the silent-pass failure mode. The denominator is fixed before any checks start. Thus a document that fails to parse is counted, reported, and visibly unchecked. It does not drop out of the run and leave a clean result behind it.

**A structural finding needs a rule before a gate can act on it.** Three of the four above are a census row. A row is not a finding by itself, because the coverage rule reads only the typed rows. An unparseable file is an `unreadable` row, and `census.entry.unread` gives an error for it, on every corpus. The same rule gives an error for an `unwalkable` row, such as a dangling link or a named pipe, unless `corpus.exclude` names the entry ([HW-DR-0168](../decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)). So an unclassifiable path left every check until `shelf.discriminator.unresolved` reported it. That rule is corpus-scoped, and it gives an error for each document whose discriminator is missing, names no kind, or is not a scalar. A missing discriminator is no error on a shelf that names a `default_kind`, because the document takes that kind. A path that no shelf claims is still a census row and no finding, unless a control names `census.document.untyped`. That rule then gives a warning for each such Markdown file, with or without front matter ([HW-DR-0148](../decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md)). A file that a shelf claims and that has no front matter is also a census row and no finding, unless a control names `census.front_matter.missing`. That rule then gives a warning for each such file, with the sentence of its census row. A generated row was also no finding, so a marker on an authored document took it out of every check. Now `generated.marker.unclaimed` gives an error for each marked file at a path that no projection declaration can write. The exception is a file that the `delivered` block of the consumer declaration states, where the package in `by` is installed ([HW-DR-0191](../decisions/0191-a-consumer-states-each-generated-file-that-a-hub-delivered-and-generate-accepts-a-stated-file.md)). A dangling edge has no row, because a row is a file and an edge is not one. `relation.target.unresolved` is the rule that carries it. Its unit is one entry of one `relations:` block, because a target that binds to nothing has no second endpoint to pair with.

A defect that stops an edge from existing needs another grain. Five of them do that, and each leaves nothing to instantiate an edge-scoped rule over.

- a `relations:` block that is not a mapping
- a relation name that no declaration holds
- an entry that is neither a target reference nor a mapping
- an entry that names no target
- a triple that one document writes twice

The unit that survives is the document that wrote the block. `relation.declaration.unusable` is document-scoped, and its view carries what phase A made of that one document. A second reading of the same front matter would be a second definition of each defect. One of the five would also disagree with the build. A repeated triple is a repeated **normalized** target, and only a resolver decides that.

`identifier.unusable` carries the sixth. A document with no `id` key is neither end of any edge. The census counts it as checked, and every relation it declares is lost. The identifier index says the same thing from the other side. It says it again for a document that writes a sequence where one identifier belongs.

The cause can also be the kind and not the document. A kind that a relation admits and that declares no identifier scheme gives one `identifier.unusable` finding, on the lock, with the count of its documents that write no `id` or a blank one ([HW-DR-0183](../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md)). That half of the rule reads the taxonomy against the census, and it creates no instance. A document of such a kind keeps a finding of its own where its `relations:` block is lost, or where its `id` is not a scalar.

Two documents that claim one identifier need a wider grain than either of them. Neither file is defective on its own. Each one declares a well-formed identifier that its scheme admits, and what is wrong is the pair. No document holds the pair. Nothing connects the two either, so `Edge` and `Neighbourhood` reach neither of them.

`identifier.claimed_twice` is corpus-scoped for that reason, and it is the first barrier this engine carries. The read set of its one instance is every row of the census that carries a document, which is the set the identifier index reads. A document-scoped instance would read one file, so its key would name one file. The verdict would then survive every edit to the other claimant, which is the edit that settles the collision. A cache that serves a verdict across that edit is the correctness bug a complete key exists to prevent.

The rule reports twice, once in each file, with one sentence that names both documents. The index reports the claimant that comes second in path order. Path order is a fact about the corpus rather than about either author. A single finding against the second file would report path order as the defect.

## Findings

The shape of a finding comes from [the assurance model](assurance-model.md#findings). The check layer carries two obligations to satisfy it:

- **Source positions.** Findings anchor to a line, which means that the parser retains spans for front-matter keys, headings, and links. This is a parser requirement that the check layer *drives*. It is also the concrete reason that an RDF projection cannot be the internal representation: spans do not survive the round trip.
- **Remediation and fixability.** Every finding states what to do. Checks that can fix mechanically say so.

## Fixability

A check may return a patch alongside a finding. The rule for whether it may return one:

> A fix is offered only when it is **mechanical and total** — one correct outcome, derivable without judgment.

To regenerate a stale projection, to add a missing reciprocal link, and to normalize front-matter key order: these are mechanical. So is a correction to the format of an identifier. To rewrite a section to satisfy a contract, to choose a summary, to resolve a conflict between two live decisions: these are not. Those carry remediation prose instead. A plausible automatic fix for them would be worse than none, because it would be applied unread.

**Fixability is the patch, and never a second field beside it.** The bar above is a test over a defect. `fixable` in a report answers a narrower question: whether `headwater check --fix` writes this correction. A finding is fixable when a patch rides with it, and two values cannot disagree where there is one. [HW-OBL-0087](../obligations/0087-fixable-has-two-readings-inside-one-engine.md) records the reading that the flag lost. The severity carries that reading: a defect whose remedy is mechanical is an error, and the engine may still write nothing.

**An error stands on one of two grounds** ([HW-DR-0142](../decisions/0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md)). The first ground is the bar above: the remedy is mechanical and total, whether or not the engine writes it. The second ground is a value: the document does not give a value that its declaration requires or admits. The subject of this ground is what a declaration covers, such as an entry that `corpus.root` requires the engine to read ([HW-DR-0168](../decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)). A missing required facet, a blank value and a value outside a closed set stand on the second ground. The document is invalid until somebody writes the value, and only a person can choose it, so no patch rides with the finding. A defect that stands on neither ground is advisory. `engine/crates/check/tests/editions.rs` lists each rule that reports an error with no patch, with its ground. It fails on a rule that the list does not name.

**The bar is per finding rather than per rule.** One rule states two defects whose remedies differ. `doesn't` expands to `does not` and nothing else, and `it's` is `it is` or `it has`, so a reader of the sentence settles the second. Both are the same rule and the same severity, and only the first carries a patch.

**A dead reference is an error, and this engine writes the repair for one case of one rule.** `relation.target.unresolved`, `link.fragment.unresolved` and `link.path.unresolved` each report a reference that reaches nothing. Each one is an error. The remedy is to repoint the reference, or to restore what it named. That is mechanical where the author finds the thing that moved. It is a judgment where nobody finds it. So the first two carry no patch. `link.path.unresolved` carries one only where the identifier claim store proves that the target, or the document that writes the link, moved to another folder with its file name kept (#2383). The claims of a whole shelf also prove where its generated index went (#2526). The store records the path at which each document minted its identifier, and nothing else in a repository records that. `link.identifier.mismatch` reports a fourth defect: a link whose text is the identifier of one document and whose path reaches another. It is an error too. It carries no patch, because the engine cannot tell whether the text or the path is wrong. A basename search is not the evidence for a moved target. A dead link to a deleted `x/README.md` would go to whichever README is left, so the search is not total.

### What a patch may say

Four shapes, and each one is a promise the engine can keep.

- **A byte range of one file, and the text to put there.** The offsets come from the parser's spans, and the patch also states what the check believes lies at them.
- **One edge half, as a relation and a target.** No offset, because the shape of the far document decides where the half goes.
- **A new file, and its contents.** The belief is that the path is free. An occupied path is a refusal and never an overwrite.
- **The value of a top-level scalar facet that the front matter already declares.** The patch states the value the check read for each facet, and it adds no key. A deletion, a re-order and an added key have no shape yet ([HW-OBL-0103](../obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)).

### A patch is written, read back, and refused

A rewrite at a wrong offset corrupts a document rather than reporting a wrong line. The offsets of a prose patch come from a [correctness root](#the-correctness-roots). So the write path carries the promise the scaffolder makes for a reciprocal half. It assumes, it tests the assumption against the file, and a wrong assumption is a refusal with nothing written.

Four guards, and every one of them holds one file at a time.

1. The range opens after the front-matter block. A facet is a different writer with a different read-back.
2. The bytes at the range are the bytes the check read.
3. The range lies inside one run of this author's prose that reads every byte it spans. A code span, a link and a block quotation each reach a rule with the markup removed. So an offset taken from the text a reader sees can land early.
4. The result parses again as the same document with the substitution in it. Every block keeps its kind, its quote depth and its runs, every run keeps its owner, and every link keeps its destination.

The fourth guard is what makes the promise, and the first three are insurance. A patch that turned a word into markup changes the parse, and a patch inside a link's destination does the same. The parse is what the guard compares.

## Severity is the check's; posture is the control's

A check reports severity. Whether that severity blocks is the **control's** business ([the assurance model](assurance-model.md)), not the check's.

This separation means that the same check serves an advisory deployment and a blocking one unchanged. Promotion of a check from advisory to blocking is then a configuration change with an audit trail, not a code change. A check that knew whether it blocks would need an edit before each promotion, and the promotion criteria would lose their force.

**The engine reads the posture at the gate, and the adopter sets it.** `headwater check --strict` fails on a live finding that is an error. It also fails on a live finding of any severity whose rule a control with `posture: blocking` discharges ([#2015](https://github.com/headwater-ai/headwater/issues/2015)). A warning therefore blocks when the adopter promotes its control, and the adopter does not raise the severity of the check. An adopter promotes a control with one `override` line in the overlay, such as `controls.CT-REL-6.posture: blocking`. The resolver refuses a posture outside `advisory` and `blocking`, so a typing error cannot leave the gate open. The adoption block and a suppression still hold a finding, because the gate reads live findings only. The text report and the JSON report name the control that blocks each such finding, with or without `--strict`. A blocking control can declare `spares: [white_space]`. Then a suspect finding does not block when its change moved only white space and its prior bytes rebuild the recorded stamp ([#2100](https://github.com/headwater-ai/headwater/issues/2100)). Indentation is not white space to that class. A blocking control can declare `{leading_white_space: [<pattern>, ...]}` in `spares`, and then a re-indent does not block at a file that one of the patterns names ([#2278](https://github.com/headwater-ai/headwater/issues/2278)). The adopter names the files, because indentation is syntax in some languages. A blocking control can also declare `spares: [existing]`. Then a finding blocks only when the change added it, so an adopter can promote a rule while old findings of it still stand ([#2103](https://github.com/headwater-ai/headwater/issues/2103)). The engine runs the rule over the prior version of each document that the change carries, and it stores no baseline. The control holds each exemption and the check does not. The exemption is a decision about the gate, and the finding stays the same finding. [HW-DR-0133](../decisions/0133-spares-is-a-member-of-the-control-and-indentation-is-content-unless-the-adopter-names-the-file.md) records the reasons for the member and for each of its three classes. A control can also turn a rule on. The engine makes an instance of an opt-in rule, such as `census.document.untyped`, only where a control names it. The posture of that control then decides whether its findings block ([HW-DR-0148](../decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md)). This answers how posture reaches a gate. It does not answer whether severity is also data in the taxonomy, which [HW-OBL-0076](../obligations/0076-a-generated-check-reads-its-severity-from-the-taxonomy.md) still asks.

## Suppression is the runner's

Checks know nothing about suppressions. The runner filters findings, records exactly what it filtered, and feeds the suppression inventory into the coverage report.

A check that handled its own suppressions could hide them. A suppression that nobody can count is indistinguishable from a rule that never fires.

A suppression has two hosts. The first is a directive in the document that the finding is on. The second is an `allow:` entry of `.headwater/corpora.yml` at the git top level, which holds the exception for one pair of corpora ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). A finding of `corpus.identifier.clash` is about two corpora and is on no document, so no directive can name it. The entry carries the same `until` and `reason`, the runner filters by the pair, and the inventory counts the entry with the directives.

## Determinism, concretely

- **The clock is injected.** `ctx.now` is a bound value, never a syscall. The SHACL sequence-expectation example forced that finding, and it applies to our own engine identically.
- **Stable ordering.** Findings sort by (path, line, check id, message). No iteration over an unordered map reaches output unsorted.
- **Complete cache keys.** The content hashes of the in-scope inputs, the taxonomy lock hash, the check version, and the injected values. A key that omits an input is a correctness bug, not a performance bug.

Same corpus, same lock, same injected clock, byte-identical output. That is what makes `generate --check` and projection freshness meaningful at all.

### A cache hit is a fact about a disk

Two rules above disagree, and this section states which one wins. Coverage records which instances a cache served. Determinism fixes the output at "same corpus, same lock, same injected clock, byte-identical output". A hit count in the report satisfies the first rule and breaks the second. The count follows from what one machine holds on disk, so two people with one tree would read two reports.

The run therefore reports the cache accounting on a second channel. The verdict goes to standard output, and the corpus, the lock and the injected values decide every byte of it. The hit count goes to standard error, which a differential over the verdict does not read.

A cache also never makes a run partial. The run creates every instance, every instance carries an outcome, and coverage counts what it counts without a cache. Change-scoped evaluation is not a partial run either. It reads the same corpus and creates the same instances. The manifest decides which of them reach a verdict, and never which documents a run visits. Every instance that a full-corpus run skips for want of a prior version reaches one there, so a scoped run evaluates more and never less. A path filter is not a partial run either. `headwater check --path` narrows the findings that a report prints and the strict exit, and never the instances that a run creates.

## The plugin interface

The interface is deliberately narrow:

```
DocumentCheck {                      // one trait per scope, and the trait is the declaration
  id()        -> CheckId
  severity()  -> Severity
  evaluate(view: &DocumentView) -> [Finding]
}
```

No filesystem, no network, no clock, no graph mutation. A plugin receives the same scoped view that a built-in check receives, and the same scope enforcement binds it. Thus a third-party check cannot break caching, cannot introduce non-determinism, and cannot see more of the corpus than it declared.

**The scope is the trait, so a host is never handed a scope claim to trust.** A plugin that wants to compare siblings implements the corpus-scoped trait, which is the only way to receive a corpus view. That is the rule of the section above, applied where it matters most.

**The obligation is not a method here, and the rule that made it one still holds.** [The assurance model](assurance-model.md) admits no orphan check, and the binding between a rule and an obligation is data. A control names the mechanism `check:<id>` and the obligations that it discharges ([the assurance model](assurance-model.md#controls-are-data)). The runner reads that register and stamps the finding. A check that named its own obligation would be a second source of truth for one binding. It could also name an identifier that no register holds. So the plugin surface is still not the place where a rule escapes the "every rule earns its place" discipline. A run names every rule that no control names. That is a report rather than a method signature. An adopter can then rebind a rule with no edit to code that they do not own.

## Where the LLM coherence sweep fits

The sweep is **not a check**, and every guarantee in this document depends on that distinction.

The sweep ([the assurance model](assurance-model.md#discharging-coherence-obligations-the-assisted-sweep)) is non-deterministic. If it lived in the cached reproducible path, it would destroy every guarantee above. It runs as a separate **sampler**, with the same finding shape and the same reporting pipeline. Its provenance is marked `agent`, it never gates, and it is never cached as if it is reproducible.

That keeps "no LLM in the validation path" literally true, because the validation path is the one that produces verdicts. Coherence findings still flow through the same tooling that a human already reads.

### Four things stop a sweep from gating, and none of them is a rule that somebody keeps

A promise that a mechanism never blocks is worth what enforces it. Four things enforce this one, in the order of how hard each is to undo.

**The compiler.** The sampler is its own crate, and that crate names `headwater-check` for the finding shape. So `headwater-check` can never name the sampler: the dependency would be a cycle and the build would refuse it. No rule can read a sweep finding, no run can carry one, and `check --strict` cannot see one. This is the argument that the adapter boundary already makes one level up, applied where the cost of an error is highest.

**The exit status.** `headwater sweep report` exits zero with findings, exits zero with every finding refused, and exits zero when it refuses the whole file. No `--strict` reaches this verb. A refusal is a verdict about the sampler rather than about the corpus, and it is tempting to exit non-zero on one. That would put a model's output on an exit status, which is the property this section exists to deny. Three non-zero exits are the caller's, and this verb decides all three. A path that the process cannot read, a `--format` that names no target, and a lock that no `taxonomy resolve` wrote. A fourth is decided before the verb is entered, and it belongs to no verb. The parse admits the flags a verb declares and refuses every other word. An unknown flag, and a flag with no value after it, are refused there. None of the four reads a byte a model wrote. [HW-IFACE-headwater-sweep](../interfaces/headwater-sweep.md) states where each one is decided, and `engine/crates/cli/tests/sweep.rs` asserts every row of it.

**The absence of a caller.** [The commit gate](https://github.com/headwater-ai/headwater/blob/main/CLAUDE.md) runs `headwater check --strict` and nothing else, and the CI job runs the verbs that [the engine architecture](engine-architecture.md) lists. Neither names this verb. A sweep runs when a person or a schedule asks for one.

The probe half of this path is where the third enforcement reads differently, and the difference is worth stating. `generate --check` runs in the CI job and it reaches the grader, because a probe result is a projection over a committed transcript. What that gate compares is bytes. A run in which the model answered every question wrongly writes a result that reports a low rate, and the gate passes over it. The gate fails on a derivation that does not agree with its source. That is a defect in the grader, the parser or the committed inputs. So no exit status carries a model's behavior, and that is the property the four enforcements exist for.

**No socket.** The sweep verbs open no connection, and no crate that they reach depends on an HTTP client. The one crate with a client is `headwater-fetch`, and only `taxonomy vendor` and `headwater releases` reach it ([HW-DR-0075](../decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)). A model that nobody can reach means that nobody wrote a return file, and a verb with no file to read says so and stops. So an unreachable model can never fail a build, because no build ever waits for one.

The engine also writes nothing. `sweep report` prints the front matter that would declare a proposed edge, and it has no `--write`. A proposal that an agent applies to itself is the same act as an agent that accepts its own draft. [HW-OBL-0108](../obligations/0108-an-agent-writes-the-acceptance-stamp-of-every-document-in-this-corpus.md) records that act at the scale of a whole corpus.

### What a suite over a sampler can hold

A check without a failing fixture does not ship, and a sampler has no such fixture, because the output under test is a model's. The suite therefore covers the two deterministic halves and states that it covers nothing else.

The plan is a function of the tree. The report is a function of a return file and the tree. Both are recorded whole and both are asserted to write one set of bytes over two runs. A return file that stands for what a model returns is written by hand, and it carries one refusal per test that the intake runs. A regression in any test then shows up as a finding that reached a reader and should not have.

One test in that suite holds a pair. The fixture corpus holds the document of [HW-OBL-0113](../obligations/0113-every-check-passes-a-document-that-is-still-the-scaffolder-s-placeholder.md), and the whole check layer runs over it. `scaffold.placeholder.unwritten` names it once for each prompt that the scaffolder wrote, and no other rule names it. The sweep intake then runs, and it still carries its own finding about the unwritten section. A check reads the exact string that the scaffolder writes. The same check also names a required section that has nothing under its heading, because an empty range is a fact and not a judgment. The sweep carries the judgment about a section that no exact string reveals.

## The correctness roots

Fixture discipline (below) covers checks. It does not cover the components that every check silently trusts. A defect in any of these produces systematically green or misdirected results, which is the silent-pass failure one level up. Each component therefore owes its own conformance fixtures, in the same spirit as "a check without a failing fixture does not ship":

- **The overlay resolver and the lock.** Every downstream verdict reads the lock. A resolver bug corrupts every check, projection, and conformance claim at once. A committed and diffable lock decreases the risk but does not test the resolver. The resolver carries its own round-trip and confluence fixtures, in the same way that Q6 already demands fidelity tests for the RDF projection.
- **Scope enforcement.** A leak silently corrupts every cache key (stated above). That makes the enforcer the correctness root for all caching and for change-scoped CI. A leak reproduces deterministically, so it looks like correct behavior. Where the enforcement is a type, the failing fixture is a program that must not compile. That fixture is a `compile_fail` doctest with a compiling twin, and the two differ only in the forbidden line.
- **The census walker.** Every coverage guarantee (OB-COV-1..3) assumes that the walk enumerates the corpus root correctly. A glob or symlink bug quietly shrinks the denominator, which is the exact failure that the census exists to prevent. The walker ships with a fixture tree of the pathological cases.
- **The parser's spans, its sentence segmentation, and the author-owned span.** Section contracts, voice checks, and prose-link extraction all trust one parse. A mis-parsed heading lets a section contract pass with no finding anywhere. The two other properties are here on measured grounds. Over this repository's own specification, most errors of a lexical checker came from the decision about which text is a sentence. The rest of that structural share came from text which quotes another author ([evaluation](../evaluations/what-a-check-can-know.md)). So the parser owns both, and no voice rule declares an exemption for either. A parser conformance corpus is part of the engine's own test surface.
- **The scaffolder.** Edges marked `created_by: scaffold` are corpus facts that nobody reviews individually. A scaffolder bug manufactures wrong edges at exactly the scale that the assisted-fraction metric celebrates. Scaffolder output goes through the same validation pipeline as authored input. That the output is generated is never a reason to trust it. **The instrument is three tests and a fixture corpus.** The first records every case whole, so a decision that changes reaches a diff. The second fails when a refusal ships with no case, which is the rule below applied to a refusal rather than to a finding. The third tests the sentence above. It scaffolds into a copy of the fixture corpus and runs this whole check layer over the result. No finding may name a document that the run wrote or edited. The one exception is `scaffold.placeholder.unwritten`, which names each prompt that the scaffolder wrote for a person to replace. The test asserts that count as well. It records the instance count beside the finding count, because a rule that stopped reading those documents would make a green run out of silence.
- **An importer**, on the scaffolder's terms and for the identical reason. Edges marked `created_by: import` arrive in bulk from a system that this corpus does not govern, and nobody reads them one at a time. A wrong imported edge produces a *correct* check result over a *wrong* graph, so no check finds it and no advisory posture helps ([the assurance model](assurance-model.md#promotion-measures-a-rule-and-not-a-producer-of-facts)). A fixture set over the importer is the instrument, and it is what lets an imported edge carry full weight ([Q19](decisions.md#q19--inbound-integration-an-external-system-of-record)).
- **External-anchor resolvers.** Write-time impact detection fires on anchor identity ([the taxonomy model](taxonomy-model.md#behavior-at-the-limits)). A resolver that mis-normalizes makes `governs` edges silently miss.
- **The cache.** A cache that can change a verdict is a store under another name. `headwater check --no-cache` and `headwater check` produce byte-identical output, and that comparison is a fixture rather than an assumption ([Q6](../decisions/0006-where-the-corpus-graph-lives-at-rest.md)).
- **Kind resolution and the graph projector**, the two components that [Q6](decisions.md#q6--where-the-corpus-graph-lives-at-rest) named. The projector now carries a check of its own rather than a warning. Every export run emits a census over the projection, and an omission that no declared loss reason covers fails the run ([distribution and federation](distribution-and-federation.md#an-export-is-a-projection-and-it-declares-what-it-dropped)).
- **The probe grader.** It re-derives every verdict from a committed transcript and a declared expectation, and nobody reads a probe result one instance at a time. A grader that evaluates a predicate wrongly returns systematically green efficacy, which is the silent pass one level up, and no probe finds it. The grader is a pure function of the transcript, the expectations and its own version. **The instrument is a fixture set of three transcripts and one property of the type.** One transcript satisfies every predicate form, one refutes every form, and one refuses every form. A grader that returns a single verdict for everything passes exactly one of the three. The property is that a satisfied verdict holds the event that satisfied it. That makes a verdict with no evidence behind it unwritable rather than untested. `generate --check` over the result document is the second half of the standing test. The projection that writes a result ships, and in a corpus that types its transcripts the generator writes a result from each one. This repository keeps its transcripts and their results outside its corpus since #2227. So here `generate --check` regrades no transcript, and the fixture set above is the standing test that still runs ([HW-OBL-0276](../obligations/0276-the-probe-transcripts-and-results-of-this-repository-are-outside-its-corpus-so-nothing-regrades-a-transcript-or-writes-a-new-result-here.md)). It ran over none while the first of the five confirmations refused the one transcript that the shelf then held ([the recorder contract](the-recorder-contract.md#what-the-engine-confirms-and-what-it-records-without-confirming)). A refusal regenerates as faithfully as a rate does. So `generate --check` cannot tell the two apart, and `headwater generate` reports a refused transcript for that reason ([AI integration](ai-integration.md#what-earns-the-grader-the-right-that-every-other-agent-facing-mechanism-is-denied)).
- **The filter of an export profile**, which is the one root whose defect nobody can repair. Every other component on this list produces a wrong result that a later run corrects. A filter that carries a document it should have withheld has released bytes across a boundary, and no run takes them back ([Q17](decisions.md#q17--governed-access-and-the-solution-layer)). The census proves that the output matches the declared partition. A differential fixture set per profile proves that the partition matches the declared predicate. Both are needed, because the census cannot see a predicate that is wrong in the same way that the output is.

## Testing: a check without a failing fixture does not ship

Every check ships with at least one fixture that it fails and one that it passes. This is the floor, not the goal.

**The floor is the firing condition, and a check also owes the discriminating condition.** The firing condition asks whether the check can fire at all. The discriminating condition asks whether an input exists on which the implemented rule and a plausible neighboring rule disagree. A fixture set can meet the firing condition in full and still never pose that choice. So an author names the neighboring rule and points at the fixture on which the two rules give different verdicts.

`link.fragment.unresolved` before #209 is the worked case. The implemented rule counted a prior anchor as a repeat when that anchor began with the slug and a hyphen. The neighboring rule, which is the correct one, counts a prior anchor as a repeat only when it is the same slug. The unit test asserted the anchors of three identical headings, and on that input the two rules agree. The input that separates them is a fourth heading whose slug extends the slug of another one. That input was in the corpus and not in the fixtures, so the defect shipped and stayed wrong for a full release ([HW-OBL-0140](../obligations/0140-a-check-can-meet-the-failing-fixture-bar-with-a-fixture-that-cannot-distinguish-the-rule-from-its-neighbour.md)).

This rule also connects to promotion ([the assurance model](assurance-model.md#promotion-advisory-to-blocking)). The false-positive rate is measured against real corpora. A check that fails on no constructed example is a check whose author does not know what it detects. That is exactly the wallpaper that the manifesto principle exists to remove.

## What this leaves open

- The `Neighbourhood(depth)` scope is speculative. If no real check needs depth > 1, the correct move is to cut it and to keep `Edge` as the only relational scope.
- Whether `Shelf` is a separate scope or only `Corpus` with a filter. `Shelf` is not a grain today, and the `Scope` block above does not name it. This matters only if sibling-comparison checks become common. The first sibling comparison did not settle it, and it could not. A taxonomy declares an identifier scheme per kind, several kinds sit on one shelf, and one kind sits on several shelves. So two claimants of one identifier need not share a shelf, and a shelf-scoped instance would pass over every collision that crosses one.
- Whether plugins are in-process (fast, but a foreign-code trust question) or subprocess (safe, but the per-instance overhead can dominate for `Document`-scoped checks). [Q1](decisions.md#q1--implementation-language) supplies a third option that answers both horns. A WebAssembly component runs in-process, and it receives no filesystem, no network, and no clock unless the host grants them. That is the plugin contract above, restated as a capability model. The plugin design makes the call, and it is not a choice between two bad options. The [Q1 spike](../evaluations/language-spike-results.md) makes this plausible and does not test it. It compiled the engine *to* WebAssembly, which is not the same as hosting a component.
