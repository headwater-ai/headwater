---
id: HW-HOW-share-one-organization-taxonomy-across-repositories-without-a-composer
status: current
status_since: 2026-12-08
summary: "A hub repository publishes the organization taxonomy once as a flattened package with a hub layer. Each repository pins that package and writes one short overlay, and a hub release moves two lines of each repository."
last_verified: 2026-12-08
title: "Share one organization taxonomy across repositories without a composer"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0145
    - HW-DR-0146
    - HW-DR-0157
    - HW-DR-0053
    - HW-DR-0025
    - engine/crates/cli/tests/shared_taxonomy.rs
---

# Share one organization taxonomy across repositories without a composer

**Audience:** an adopter of Headwater with one taxonomy for a whole organization and several repositories that use it.

Without this guide, each repository needs a composer: a script that copies the shared declarations into the overlay of each repository. The script also rewrites the namespace, moves folders and writes one exclusion for each shared page. This guide replaces the script with two parts:

- A **hub** repository states the taxonomy once and publishes it as one flattened package.
- Each **consumer** repository pins that package and writes one overlay with its own lines.

[HW-DR-0145](../decisions/0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md) makes the overlay of an assembly the **hub layer**. The hub layer may add, override and remove at any address, and it applies after every bundle that the recipe selects. [HW-DR-0146](../decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md) lets a shelf path open with `{root}`, so that each consumer reads the shelf from its own corpus root.

This guide uses the hub package `acme/hub` and a consumer whose corpus is `docs/planner`. Use your own names in their place. `engine/crates/cli/tests/shared_taxonomy.rs` runs the blocks of this guide as they are written.

## Before you start

- A `headwater` engine at 0.9.0 or later. An earlier engine refuses a hub layer that adds or overrides, and it does not read `{root}`. [The tutorial](../tutorials/your-first-governed-corpus.md#before-you-start) says how to install the binary.
- A hub repository that you own.
- The published package `headwater/standard`, as a release of it writes it. A corpus that pins the package keeps a copy in `.headwater/packages/headwater-standard/`.
- One or more consumer repositories.

## Steps

### Put upstream in the hub

Put the published package `headwater/standard` in the hub at `upstream/headwater-standard/`. Keep the files as the release wrote them.

The recipe can go in one of two places. This guide writes it in the copy of upstream, at `upstream/headwater-standard/assemblies/acme/`, and such a recipe declares no `from.digest`. The other place is a folder of the hub outside the copy, such as `acme/`, and then the copy stays as the release wrote it. A recipe in that folder declares `from.digest`, the digest of the release of upstream. That form needs engine 0.10.0 or later. Run the publish with `--assembly acme --from upstream/headwater-standard`, where `acme` is the folder. The publish compares the copy with the digest before it reads a file of it. [The taxonomy verb](../interfaces/headwater-taxonomy.md) states both forms.

### Write the recipe

Write the recipe of the hub:

```yaml
# upstream/headwater-standard/assemblies/acme/assembly.yml
assembly: acme
package: acme/hub
version: 1.0.0
from:
  package: headwater/standard@5.10.1
  bundles: [design-spec, evidence-and-obligation, decision-record]
overlay: overlay.yml
```

Write the version of upstream that you put in the hub after `headwater/standard@`. The manifest `upstream/headwater-standard/package.yml` states it. `bundles` selects the bundles of upstream that the organization uses.

### Choose the version of the hub

Give the hub a version line of its own, such as `1.0.0` in this guide. Every range reads that form, and the published manifest records the version of upstream in `distribution.derived_from`.

If you want the version of upstream in the version of the hub, write `5.10.1-acme.1`, then `5.10.1-acme.2`. This form is a SemVer pre-release. Obey these rules when you use it:

- Use an engine at 0.11.0 or later in the hub and in each consumer. An earlier engine publishes and vendors this version, and it refuses the version in `--to` and in `headwater taxonomy migrate`.
- Name the pre-release in each range. `5.10.1-acme.1` sorts below `5.10.1`, and `>=5.10 <6` does not take it. Write `--to 5.10.1-acme.1`, or a range such as `>=5.10.1-acme.1 <6`. [HW-DR-0157](../decisions/0157-a-package-version-is-read-as-semver-2-0-0-and-a-pre-release-satisfies-only-a-range-that-names-one.md) gives the rule.
- Do not publish `5.10.1` first and `5.10.1-acme.1` after it under one package name. That is a move down, and `headwater taxonomy migrate` refuses it.
- Write `acme.1` and not `acme.01`. SemVer refuses a number with a leading zero.
- Do not number the revisions with `+acme.1`. SemVer gives build metadata no order, so no migration runs between two such versions.

### Write the hub layer

Write the declarations of the organization in the hub layer:

```yaml
# upstream/headwater-standard/assemblies/acme/overlay.yml
add:
  facets.domain:
    type: string
    values: [shared]
    required: false
    volatility: stable
    guidance:
      shared: the document belongs to no one team and every team reads it
  kinds.runbook:
    is_a: governed_document
    purpose: behavior
    write_when: an operator needs the steps that run a service
    voice: narrative
    lifecycle: standard
    identifier: {scheme: runbook_id}
    facets: {require: [title]}
    sections: {require: [Steps]}
  shelves.runbooks:
    title: Runbooks
    path: "{root}/runbooks/**"
    homogeneous: true
    kind: runbook
    layout: "{slug}.md"
  identifier_schemes.runbook_id: {pattern: "{namespace}-RUNBOOK-{slug}", allocation: minted-once}
add_to:
  kinds.decision.facets.require: [domain]
override:
  shelves.decisions.path: "{root}/decisions/{namespace_lower}-*.md"
  shelves.decisions.layout: "{namespace_lower}-{seq:04d}-{slug}.md"
```

This hub layer adds the facet `domain`, the kind `runbook` with its shelf and its identifier scheme, and it moves the decision shelf of upstream. Obey these rules when you write a hub layer:

- Open each shelf path with `{root}`. Then each consumer reads the shelf from its own corpus root. A consumer that lists several roots reads it from each of them, and its `headwater new` names the folder with `--directory`. Engine 0.20.2 and earlier refuse a `{root}` shelf there. An output can go into one root as `{root:<id>}/INDEX.md`. Then each consumer must give that identifier to one of its roots, on an engine after 0.20.2 ([name the roots](govern-a-monorepo-as-one-corpus.md#name-a-root-and-put-a-file-in-it)). A facet with `value_from: root` takes the identifier of the root as its value. A layer that declares one makes every consumer name its roots, also a consumer with one root. A shelf of upstream is written from the repository root, such as `docs/decisions/**`. To move it, override its `path`.
- Write `{namespace_lower}` in a shelf path or a layout to put the namespace of each consumer in its file names.
- Do not write `namespace:`. A published package declares no namespace ([HW-DR-0025](../decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md)), and the publish refuses one.
- Give a guidance line to each value of a facet with a closed value set. The resolver refuses a value that has no guidance.
- To add a lifecycle state, add it to `vocabularies.lifecycle_state`. The hub layer reads the source package, where `facets.status.values` refers to that vocabulary and is not a list yet.

The hub layer may also remove a declaration with `remove` and `remove_from`. When you remove a declaration, also change each declaration that names it. The publish runs every rule over the result and refuses a reference to a removed declaration.

### Publish the hub

Run the publish from the hub repository:

```sh
headwater taxonomy publish --assembly acme --from upstream/headwater-standard --out release/1.0.0
```

The publish resolves the recipe with its hub layer and writes one flattened package to `release/1.0.0/`. The package has no bundles. The publish finds a clash once, in the hub, and not in each repository. When it refuses, it writes nothing and names the line of the hub layer.

The release record `release/1.0.0/release.yml` states the digest of the package. Give the folder `release/1.0.0/` and its digest to each consumer.

If you want fewer files in the package, add the line `one_file: true` to the recipe. The publish then writes the taxonomy, the conformance rules and the release record into `package.yml`. Over `headwater/standard`, the folder has two files: `package.yml` and one doctrine document. There is no `release.yml`. Take the digest that the publish prints, which is also at `digest:` in the `release:` block at the end of `package.yml`. The hub and each consumer then need engine 0.19.0 or later.

### Declare the consumer

In the consumer repository, write `.headwater/taxonomy.yml`:

```yaml
# .headwater/taxonomy.yml
taxonomy:
  package: acme/hub
  version: 1.0.0
  digest: sha256:<the digest from release.yml>
  overlay: .headwater/overlay.yml
corpus:
  namespace: PLAN
  root: docs/planner
  exclude:
    - path: docs/planner/org/**
      reason: the hub's pages, vendored for reading; the hub's own corpus governs them
```

Declare a corpus whose code is outside its folder at the repository root, with `corpus.root`. A corpus in a subfolder cannot govern code outside that folder. In this example, `.headwater/` is at the repository root, and a decision under `docs/planner/` can govern a file under `servers/`.

When the consumer keeps a copy of the pages of the hub, one glob in `corpus.exclude` excludes all of them. The census then counts them as excluded, and not as untyped. Write the glob from the repository root.

### Write the consumer overlay

Write `.headwater/overlay.yml`:

```yaml
# .headwater/overlay.yml
add:
  facets.domain.guidance.planner: the document belongs to the planner team
add_to:
  facets.domain.values: [planner]
```

You can also write the overlay as a block of `.headwater/taxonomy.yml`, in place of the path under `overlay:` ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). The overlay holds the values of `domain` of the repository and, if necessary, one kind of its own with its shelf. Every other declaration belongs to the hub. A consumer that adds neither needs no overlay: omit the file and the `overlay:` line. An engine before 0.17 does not read `corpus.namespace`, so each consumer needs engine 0.17 or later.

**When you add a value of `domain`, also add its guidance line.** If you do not, `headwater taxonomy resolve` refuses the value.

### Vendor, resolve and check

Run these commands in the consumer repository:

```sh
headwater taxonomy vendor ../hub/release/1.0.0
headwater taxonomy resolve
headwater check --strict
```

Write the path of the release folder in place of `../hub/release/1.0.0`. The shelves in the lock are now under `docs/planner`, such as `docs/planner/runbooks/**`. `headwater new decision --title "<the title>" --facet domain=planner` writes `docs/planner/decisions/plan-0001-<slug>.md`.

### Take a new hub release

When the hub publishes a new release, do these steps in each consumer:

1. In `.headwater/taxonomy.yml`, write the new `version:` and the new `digest:`.
2. Run `headwater taxonomy vendor` with the new release folder.
3. Run `headwater taxonomy resolve`.
4. Run `headwater check --strict`.

A hub release moves the pin, which is the `version:` line and the `digest:` line, and no other line of the consumer. The overlay does not change.

### Know who owns each line

| What | Who owns it | Where |
|---|---|---|
| The selection of upstream bundles | the hub | the recipe |
| Kinds, facets, shelves, lifecycles and identifier schemes of the organization | the hub | the hub layer |
| The namespace | each consumer | `.headwater/taxonomy.yml` |
| The values of `domain` and their guidance lines | each consumer | the consumer overlay |
| One kind of the repository, with its shelf | each consumer | the consumer overlay |
| The pin and the corpus root | each consumer | `.headwater/taxonomy.yml` |

## How to know it worked

- `headwater taxonomy publish --assembly acme` exits 0 in the hub, and `release/1.0.0/` holds no `bundles/` folder.
- `headwater check --strict` exits 0 in each consumer.
- The census of `headwater check` in each consumer counts the pages of the hub as excluded, and it counts no untyped file under the corpus root.
- After a hub release, `git diff` in each consumer shows two changed lines of `.headwater/taxonomy.yml` and no change to `.headwater/overlay.yml`.
