---
id: HW-DR-0125
status: current
status_since: 2026-12-02
summary: "A monorepo with one documentation set per service is one corpus, with one lock and one graph. Its declaration lists the roots under corpus.roots. A link between two roots is an ordinary link, and one claim store keeps identifiers unique. Separate corpora with separate locks still meet only through harvests."
last_verified: 2026-12-02
title: "125 — A monorepo is one corpus whose declaration lists several roots under one lock"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  governs:
    - engine/crates/resolve/src/roots.rs
  constrains:
    - HW-DR-0009
    - HW-DR-0099
  traces_to:
    - HW-DR-0029
---

# 125 — A monorepo is one corpus whose declaration lists several roots under one lock

## Context

[HW-DR-0009](0009-multi-repository-corpora.md#context) says that a corpus is one taxonomy and one root. It says that a monorepo with several documentation sets is several corpora, each with its own lock. [The conceptual model](../spec/conceptual-model.md#the-corpus) said the same. The engine read one root: the consumer declaration named `corpus.root`, and the census walked that one directory.

An adopter keeps one documentation set beside each service in one repository ([#2105](https://github.com/headwater-ai/headwater/issues/2105)). The sets share one taxonomy. To check all of them, the adopter ran one declaration for each set, each with its own base. A link from one set into another then read as a path that does not exist. The adopter held 78 `link.path.unresolved` findings as debt and cut 4 READMEs to pointers. [HW-DR-0099](0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md) adds a second cost: no rule compares the identifier schemes of two locks, so two sets with two locks can mint one identifier.

The owner ruled on the issue on 2026-12-01: "One corpus, many roots." A monorepo is one corpus. Its declaration holds a `corpus.roots` list. A link between roots is an ordinary link, with one lock and one graph, and there is no host corpus.

## Decision

**A corpus is one taxonomy and one declaration, and the declaration names one root or more.** `corpus.root: docs` names one root. `corpus.roots` lists several, one path on each line. The census walks each root and merges the entries in path order, and every rule reads the one census.

**Note, 2026-12-28.** `corpus.roots` can also be a mapping from an identifier to a path, by [HW-DR-0207](0207-a-root-shelf-path-stands-for-each-corpus-root.md). Each refusal below holds for the mapping. The identifier has a use only where a path names one root, as `{root:<id>}`.

**The declaration is refused when the census cannot walk it as one corpus.** [`headwater check`](../interfaces/headwater-check.md#preconditions) lists each refusal. A declaration with both keys or with neither key is refused, and so is an empty list. A member that is not one path is refused, and so is a member with a wildcard. A member that is absolute or that climbs out of the repository is refused. Two members that name one directory are refused, and so are two members where one is under the other. An overlap walks a file twice, and the census states that each file under a root gives exactly one entry. A wildcard is refused until an adopter asks for a pattern such as `contexts/*/docs`.

**A link between two roots is an ordinary link.** The link binder joins a destination against the repository base and not against a root. So a link to a file under another root binds as a corpus target. `link.fragment.unresolved` and `link.identifier.mismatch` read it as they read any link of the corpus.

**One claim store keeps identifiers unique.** A repository has one claim store under `.headwater/ids/`, and `identifier.claimed_twice` reads the whole census. When the census holds both roots, it reports one identifier that a document under each root declares.

**`headwater check --path <root>/**` is the report for one root.** It narrows the report and not the run ([#2101](https://github.com/headwater-ai/headwater/issues/2101)). So a CI step for one team reads its own root, and the run still reads every link and every identifier.

**Roots are not corpora, and `harvests` is unchanged.** Corpora with separate locks still meet only through `harvests`: another repository, or a vendored corpus beside its host. A reference between two such corpora still runs upward and never to a sibling ([distribution and federation](../spec/distribution-and-federation.md#the-tier-above-a-corpus-harvests-it)). The gap that HW-DR-0099 records stays open for corpora in two repositories. For corpora in one repository, `corpus.identifier.clash` closes it ([HW-DR-0127](0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)).

**The test of [HW-DR-0029](0029-q29-whether-a-corpus-root-may-contain-code-and-what-an-interface-contract-may-reach.md) applies to each root.** No root holds code. A code directory between two roots is in neither root, and the census has no row for it.

## Consequences

This record constrains HW-DR-0009. A monorepo with one taxonomy is one corpus with several roots, and not several corpora. HW-DR-0009 still holds for separate corpora in one tree, which keep their own locks and their own taxonomies. This record also constrains HW-DR-0099: for sets that share one taxonomy, one declaration with several roots removes the second lock that HW-DR-0099's remedy works around.

The site generators read every root through one site root, which is the deepest directory that holds every corpus root. With one root it is that root, so a corpus with one root sees no change ([the site root](../interfaces/headwater-site.md#the-site-root)). The corpus descriptor writes `roots` in place of `root` for several roots, and that member moved its version to `1.2`. A corpus with one root writes `root` and no `roots`.

**What reopens this.** An adopter who needs a separate taxonomy for each context in one repository reopens it. Several roots share one taxonomy, so that adopter needs several corpora. The rule that a path resolves to exactly one corpus is still not implemented.
