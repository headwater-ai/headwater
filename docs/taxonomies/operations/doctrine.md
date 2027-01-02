---
id: HW-LIB-operations
title: "The operations taxonomy"
status: current
status_since: 2027-01-02
summary: "The operations entry types a runbook and an alert playbook. A component guide, a host profile and a postmortem stay out, and the page gives the overlay for the first two."
last_verified: 2027-01-02
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
---

# The operations taxonomy

Two kinds for a person who operates a running system. A playbook says what an alert means and what to do about it. A runbook gives the steps of one operation.

This entry declares two kinds, one purpose, two shelves and two identifier schemes. It requires no other entry. This file states what the tradition is, why each declaration is here, and which documents of an operations team stay out.

## The prior art

**Google, *Site Reliability Engineering*, the [introduction](https://sre.google/sre-book/introduction/).** The book says that recording the best practices ahead of time in a "playbook" "produces roughly a 3x improvement in MTTR". MTTR is the mean time to repair.

**Google, *The Site Reliability Workbook*, the chapter [Being On-Call](https://sre.google/workbook/on-call/).** "Playbooks contain high-level instructions on how to respond to automated alerts." The next sentence says that they "explain the severity and impact of the alert", with "debugging suggestions and possible actions to take". The chapter also says: "Details in playbooks go out of date at the same rate as production environment changes." It calls the content of a playbook "a contentious topic". Some engineers keep an entry general, and others write it step by step.

**AWS, *Well-Architected Framework*, Operational Excellence, [OPS07-BP03](https://docs.aws.amazon.com/wellarchitected/latest/operational-excellence-pillar/ops_ready_to_support_use_runbooks.html) and [OPS07-BP04](https://docs.aws.amazon.com/wellarchitected/latest/operational-excellence-pillar/ops_ready_to_support_use_playbooks.html).** "A runbook is a documented process to achieve a specific outcome." "Playbooks are step-by-step guides used to investigate an incident." "In many cases, playbooks identify the root cause that a runbook is used to mitigate." AWS keeps these two pages for historical reference, and each one names the Framework whitepaper as the current text.

**Two public sets of alert pages.** [prometheus-operator/runbooks](https://github.com/prometheus-operator/runbooks) publishes a template with four headings: `Meaning`, `Impact`, `Diagnosis` and `Mitigation`. 104 of its 108 alert pages have all four. [openshift/runbooks](https://github.com/openshift/runbooks) has all four on 289 of the 317 pages under `alerts/`. The counts are of 2027-01-02, at the revisions `a685d14c` and `dbe71e8e`. A page is every `*.md` file except `_index.md` and `README.md`.

## The two words, and which source this entry follows

**The sources do not agree on the words.** Both repositories above call an alert page a "runbook". The Google books and AWS call it a playbook. AWS also keeps "runbook" for the other document, the steps of one operation.

This entry follows the Google books and AWS, because a library needs two names for two documents. A reader of a playbook has an alert and does not know the cause. A reader of a runbook knows what to do and needs the order of the steps. A team that writes "runbook" for both puts its alert pages on the `playbooks` shelf.

**An Ansible playbook is another thing.** It is a file that a program runs, and it is not a document of this kind. An infrastructure repository that has a `playbooks/` directory of Ansible files keeps them outside `docs/playbooks/`.

## The two kinds

| Kind | Purpose | Shelf | Required sections | Identifier |
|---|---|---|---|---|
| `runbook` | `operation` | `runbooks`, at `docs/runbooks/**` | `Steps` | `{namespace}-RUN-{slug}` |
| `playbook` | `operation` | `playbooks`, at `docs/playbooks/**` | `Meaning`, `Impact`, `Diagnosis`, `Mitigation` | `{namespace}-PLAY-{slug}` |

**The four headings of a playbook are the ones that two repositories share.** They also match the sentence of the Workbook. The severity of the alert is under `Meaning` and its effect is under `Impact`. The debugging suggestions are under `Diagnosis`, and the possible actions are under `Mitigation`.

**`Steps` is the one heading that a runbook has to have.** The example template of AWS has two headings, `Runbook Info` and `Steps`. The first one is a table of an identifier, an author and a date, and the front matter of a Headwater document already holds them. [Finding 1](#findings) states how far `Steps` holds outside AWS.

**Each identifier holds a slug and no number.** An alert rule or a chat message names the page, and a name says more there than a number does. `minted-once` keeps the identifier when the title changes.

**No kind here names a voice or a style rule of its own.** Both bind the `declarative` voice of the base and inherit its language regime.

## The purpose, and why it is new

`purposes.operation` takes a person who operates a running system from a trigger to a known result. The trigger is an alert or a decision to carry out an operation.

No purpose of the base serves that reader. `rationale` explains a choice. `behavior` states what the system does, and a person who answers an alert needs to know what to do.

The `diataxis-site` entry declares `purposes.procedure`, for a reader who completes a task or learns a capability. That is near, and criterion 6 of the [library index](../README.md#admission-criteria) closes the address to this entry. A dependency on `diataxis-site` would bring four kinds and four shelves for one purpose. So this entry declares a purpose with another name, as `requirement-verification` does beside `brd-prd`. An adopter can select both entries.

## Why this entry is here, when it tests no new mechanism

The library index held "Operations" as a candidate, with one reason against it. Freshness is already a required role of the base, so the candidate tests a mechanism that the library already has. That is true, and it is not a reason to refuse the entry. The seven criteria ask for a tradition, its whole anatomy and a corpus. None of them asks for a new mechanism.

What the library did not have is the document. No entry had a kind, a section contract, a shelf or a purpose for a person who answers an alert. The base then applies freshness with no declaration here. Every document carries `last_verified`, and it is stale 180 days after that date. That matters more for these documents than for most, because the Workbook says that a playbook goes out of date as fast as production changes.

The owner ruled on 2027-01-02 that the entry ships ([#2985](https://github.com/headwater-ai/headwater/issues/2985)).

## What this entry does not declare

Three more documents of an operations team were candidates. Each one stays out for its own reason.

**A component guide**, the page beside the code of one component that says what it is and how to change it. No source that this entry cites defines it as a type of document. The nearest two are parts of something else. The [run book template of Skelton Thatcher](https://github.com/SkeltonThatcher/run-book-template) has a section "Service or system overview" inside one larger manual. GitLab keeps a page for each service at `docs/<service>/README.md`. A script generates a part of 202 of those 230 pages from a service catalog. A component guide also says what the system does, and the base purpose `behavior` already serves that.

**A host profile**, the page that describes one machine. The tradition is ITIL, and its object is a configuration item in a configuration management database. That is a row of data and not a page that a person writes. Criterion 1 refuses a kind that the library invents.

**A postmortem.** Its tradition is good: chapter 15 of the Google book describes it. It records what happened, so it serves `evidence`, and `evidence-and-obligation` holds that purpose. An entry that requires that bundle also needs `decision-record` or `design-spec` in the selection ([finding 3 of `requirement-verification`](../requirement-verification/doctrine.md#findings)). Every adopter of a runbook would pay that cost. The postmortem stays a [candidate](../README.md#the-candidate-backlog-and-what-became-of-it) of its own.

**A relation.** The base `governs` runs from any governed document to a code path. So a playbook can govern the alert rule that it explains, and a runbook can govern the script that it runs.

**A governed scope.** `anchors.code_path.scope` lists the files that a corpus expects its documents to govern, and those are the paths of one repository. A list here would be a guess. It would also hold the address that an adopter has to write, and an `add` of an address that exists is refused ([HW-DR-0147](https://github.com/headwater-ai/headwater/blob/main/docs/decisions/0147-an-overlay-add-that-writes-a-leaf-a-bundle-adds-is-a-collision-and-taxonomy-diff-reports-it-under-addressability.md)).

### The overlay that adds a component guide and a host profile

An adopter who keeps one page for each component and one for each host declares both kinds in its own overlay. The two schemes take the namespace that [What a consumer writes](#what-a-consumer-writes) states. `engine/crates/cli/tests/operations_bundle.rs` runs this block as it stands:

```yaml
add:
  identifier_schemes.component_guide_id: {pattern: "{namespace}-COMP-{slug}", allocation: minted-once}
  identifier_schemes.host_profile_id: {pattern: "{namespace}-HOST-{slug}", allocation: minted-once}

  kinds.component_guide:
    is_a: governed_document
    purpose: behavior
    write_when: a component was added, or what a person has to know to change it was changed
    identifier: {scheme: component_guide_id}
    voice: declarative
    lifecycle: standard
  kinds.host_profile:
    is_a: governed_document
    purpose: behavior
    write_when: a host was added, or its role or its configuration was changed
    identifier: {scheme: host_profile_id}
    voice: declarative
    lifecycle: standard

  shelves.component_guides:
    title: Component guides
    path: docs/components/**
    homogeneous: true
    kind: component_guide
  shelves.host_profiles:
    title: Host profiles
    path: docs/hosts/**
    homogeneous: true
    kind: host_profile

  anchors.code_path.scope:
    - {pattern: "components/**", reached_by: [component_guide]}
    - {pattern: "hosts/*.yml", reached_by: [host_profile]}
```

`components/**` and `hosts/*.yml` are the places to change. Each guide then states `governs` over its component, and each profile over its host file. `headwater taxonomy audit` names every component file and every host file that no such page governs. `headwater check` reports a file that a change adds to either place with no page that governs it.

The block keeps the pages under `docs/`. To keep a guide in the directory of its component, move the shelf there and set `corpus.root` to a directory that holds both trees.

## What a consumer writes

The name of the bundle in `.headwater/taxonomy.yml`, and one namespace in the same file, when it is not there already:

```yaml
taxonomy:
  bundles: [operations]
corpus:
  namespace: ACME
```

A consumer that states a namespace for each scheme, and has no `corpus.namespace`, adds two leaves to its overlay: `identifier_schemes.runbook_id.namespace` and `identifier_schemes.playbook_id.namespace`.

An adopter whose runbooks have other headings replaces the contract with an `override` of `kinds.runbook.sections` in the same overlay.

## The core, declared

Criterion 5 of the [library index](../README.md#admission-criteria) asks each entry to state its relationship to the invariant core. This is a full entry that serves neither core purpose, and the base satisfies each clause. [HW-DR-0079](https://github.com/headwater-ai/headwater/blob/main/docs/decisions/0079-criterion-5-admits-naming-or-extending-a-core-serving-kind-and-a-facet-only-entry-ships-no-templates-directory-under-criterion-2.md) admits that when the entry names the declarations.

| Core requirement | What satisfies it | Declared by |
|---|---|---|
| `facet_role: state` | `facets.status` | the base, inherited through `governed_document` |
| `facet_role: freshness` | `facets.last_verified` | the base, the same way |
| `facet_role: scent` | `facets.summary` | the base, the same way |
| `purpose: rationale` | `kinds.decision` | the base |
| `purpose: behavior` | `kinds.specification` | the base |
| `relation_family: succession`, lifecycle-sensitive | `relations.supersedes` | the base |

## The worked instance

Criterion 4 asks for a corpus from outside. The [fixtures](https://github.com/headwater-ai/headwater/blob/main/docs/taxonomies/operations/fixtures/README.md) hold eight pages: five alert pages of prometheus-operator, under Apache-2.0, and three procedures of GitLab, under MIT. All eight are typed, with no edit to a body. Seven meet the section contract of their kind. The eighth is a pointer to another page, and the run reports its four missing headings. The page states the source, the revision, the license, each digest and the run.

## Findings

These follow the rule that the [library index](../README.md#where-a-finding-goes) states. None of them is tier 1, so none of them holds the entry.

**1. Tier 2. `Steps` is the heading of one source and not a convention.** AWS has it in its example template. In the GitLab repository, 16 of the 1,006 pages under `docs/` have a `## Steps` heading, at the revision that the fixtures pin. The three GitLab pages of the fixtures are three of those 16, so the run does not show that a runbook of GitLab usually passes. `diataxis-site` records the same gap as [its finding 1](../diataxis-site/doctrine.md#findings). The four headings of a playbook have no such gap.

**2. Tier 2. The sketch of the specification and this entry are not the same.** The sketch of bundles in [distribution and federation](https://github.com/headwater-ai/headwater/blob/main/docs/spec/distribution-and-federation.md) has `operations: {requires: [procedure]}`. This entry requires nothing and has a purpose of its own. [HW-OBL-0018](https://github.com/headwater-ai/headwater/blob/main/docs/obligations/0018-the-bundle-set-is-a-guess-about-how-adopters-cluster.md) holds the difference.

**3. Tier 3. Two readings that no document covers.** The two kind names follow one side of a disagreement between sources. One required heading stands for the whole structure of a runbook. Both go to [HW-OBL-0192](https://github.com/headwater-ai/headwater/blob/main/docs/obligations/0192-assumptions-that-a-library-entry-takes-where-the-specification-does-not-speak.md).
