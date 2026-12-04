---
id: HW-DR-0127
status: current
status_since: 2026-12-03
summary: "A harvests entry can name a corpus in the same repository and one of its exports. The engine reads that corpus live, with no committed file and no digest. One relation can point into several live sources, and the identifier picks the source. Every corpus under the git top level is compared for an identifier clash, which is an error. No derived export is stored."
last_verified: 2026-12-03
title: "127 — A harvests entry reads a corpus in the same repository live, and every corpus in a repository is checked for an identifier clash"
provenance:
  warrant: asserted
  drafted_by: claude-fable-5-2
relations:
  governs:
    - tools/measure/sibling-corpus.sh
    - tools/measure/sibling-corpus-fixtures.sh
    - engine/crates/api/src/live.rs
    - engine/crates/check/src/harvest_live.rs
    - engine/crates/api/src/corpora.rs
    - engine/crates/check/src/corpora.rs
  constrains:
    - HW-DR-0009
    - HW-DR-0125
    - HW-DR-0099
---

# 127 — A harvests entry reads a corpus in the same repository live, and every corpus in a repository is checked for an identifier clash

## Context

[HW-DR-0009](0009-multi-repository-corpora.md) rules that the tier above a corpus harvests a pinned export, which is a committed file with a digest. It gives three reasons: no network at check time, the 100 ms budget of a route query, and a source that the tier cannot reach. All three are about another repository. None of them applies to a corpus in the same working tree.

**The pinned form costs two hand steps for a corpus in the same tree.** `harvest::declared` in `engine/crates/import/src/harvest.rs` requires `harvests.<name>.at`, and `harvest::open` reads only the bytes at that path. A pin with no digest binds nothing. So each change to the sibling corpus costs two steps. The first is to run `headwater export` and commit the file. The second is to write the new digest into `.headwater/taxonomy.yml`. When nobody does either step, the old export stays pinned, and nothing reports that the sibling moved. When somebody does only the first step, every anchor into the sibling stops resolving.

**No rule compares the identifier schemes of two locks.** [HW-DR-0099](0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md) rules that a namespace makes a collision unlikely and does not rule one out. `identifier_integrity` in `engine/crates/resolve/src/rules.rs` compares every pair of schemes with `Template::disjoint`, inside one lock only. On 2026-12-03 this repository held four locks: its own, and three test fixtures under `engine/crates/cli/fixtures/`.

**One corpus with several roots does not answer this.** [HW-DR-0125](0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) makes a monorepo with one taxonomy one corpus. Two documentation sets that need different taxonomies stay two corpora, and they still meet only through `harvests`.

The owner ruled on [#2219](https://github.com/headwater-ai/headwater/issues/2219) on 2026-12-03, and the issue body carries the answers as rulings 1 to 10. This record states them under the same numbers, so that a later change can cite one by its number. Two more rulings of the same day touch the same sentences of HW-DR-0009, and this record carries them too. They are the ruling on [#504](https://github.com/headwater-ai/headwater/issues/504) and the display rule of [#2220](https://github.com/headwater-ai/headwater/issues/2220).

## Decision

**1. A `harvests` entry can name a corpus in the same repository, and the engine reads that corpus live.** One corpus with several roots is not the answer for corpora that need different taxonomies.

**2. This record amends HW-DR-0009 and does not supersede it.** The pinned export stays the only form for a corpus in another repository. The three reasons of HW-DR-0009 still hold there.

**3. The read runs one way.** When corpus A reads corpus B, A is the tier above B. So the upward-only rule of HW-DR-0125 holds unchanged. A cycle of live entries is refused, and the finding names every corpus in the cycle.

**4. A reads the export that the entry names, and never all of B.** B declares the export, so the filter is B's decision, as HW-DR-0009 already rules for a pinned export. An anchor in A to a document that the export does not carry is a finding. The finding names the entry and the export. The owner's reason: "an agent could read something unlinkable like a tech spec, but it could be linked in the documentation - it would be invisible and we wouldn't be able to depend on that knowledge." So an agent can read a document that B does not share, and no document in A can depend on it.

**5. Only the live form is new.** The pinned form does not change, and it gets no new behavior. The cases of `engine/crates/cli/tests/harvest.rs` pass unchanged.

**6. The live form has fields of its own.** It names the root of the corpus and the export, for example with `corpus:` and `export:`. It carries no `at` and no `digest`. An entry that mixes the two forms is refused, and the message names the entry. The change that builds the form chooses the two field names.

**7. The declaration does not copy a namespace.** The engine reads the schemes of each corpus from the lock of that corpus.

**8. Every corpus in the repository is compared for a clash, and not only a pair that an entry connects.** The engine finds every corpus under the repository root, whichever corpus the check runs in. So every corpus sees the same answer. A declared skip list excludes paths such as test fixtures. The purpose is to report a clash on the day a corpus is created, and not on the day somebody adds the first link.

**9. A clash is an error.** Two corpora clash when a scheme of one and a scheme of the other can spell one identifier. `Template::disjoint` decides that, as it does inside one lock. The finding names both corpora and both schemes. The `allow` directive, with its required `until`, covers a deliberate exception.

**10. One relation can point into several live sources, and the identifier picks the source.** Each live source keeps an anchor kind of its own. A relation can list several of those kinds as its target. The engine routes an identifier to the one source whose schemes match it, and ruling 9 makes that source unique. An identifier that matches no source is a finding. A pinned source keeps the tagged form, which is one anchor kind and one relation for each source. [#2221](https://github.com/headwater-ai/headwater/issues/2221) moves the pinned form to the routed form.

### What the ten rulings left open

The ten rulings do not settle four points, and each later change needs all four. The owner ruled the third on 2026-12-03, and the session that ran the build of #2219 ruled the other three on the same day. [One comment on #2219](https://github.com/headwater-ai/headwater/issues/2219#issuecomment-7371212501) records all four.

**The repository root is the git top level.** A live entry names its corpus by a path from the top level of the git work tree. So two sibling corpora, such as `services/a` and `services/b`, can name each other. The search of ruling 8 starts at the same directory for both. `harvests.<name>.at` of the pinned form stays relative to the root that the verb reads. No ruling says what the engine does where the root is in no git work tree. The change that builds the live form states that case before it builds. The parent of that build ruled the case on [#2219](https://github.com/headwater-ai/headwater/issues/2219#issuecomment-7384170812) on 2026-12-04. Such an entry binds nothing, and the check reports it by name. The engine does not read the corpus against the root of the verb.

**A corpus is a directory that holds `.headwater/taxonomy.lock`.** Ruling 7 reads the schemes from the lock, so the lock is the mark. On 2026-12-03 this repository also held three `.headwater/taxonomy.yml` declarations with no lock, under `docs/taxonomies/`. Such a directory is not a corpus under this rule. [The assurance model](../spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for) forbids a silent pass, so the change that builds the search states what it reports for one.

**The skip list is one file at the git top level.** The comment records the ruling of the owner in these words: "one repository-level file at the git top level, which every corpus reads. So every corpus sees the same answer, as ruling 8 requires." A list in the declaration of each corpus would give each corpus a different answer. The comment leaves the path and the key to the change that builds the search. Its examples are "a list in the top-level `.headwater/` declaration or a small `.headwater/corpora.yml`".

**Nothing stores a derived export.** The engine derives the export of a sibling only inside `headwater check`. Every other reader binds an anchor from the identifier schemes of the sibling's lock, and it reads no document of the sibling. So a live entry adds no derivation to `headwater route` or to `headwater explain`. The build of the live form fixed this on [#2219](https://github.com/headwater-ai/headwater/issues/2219) on 2026-12-04. Nothing is stored, so nothing can go stale, and there is no rule that invalidates. Each run that derives an export reads the tree as it is. *The measurement* below states what that costs.

### Two rulings of the same day

**Each harvested source has an anchor kind of its own.** The owner ruled on #504 on 2026-12-03: "one anchor kind per source repository". HW-DR-0009 says "a solution corpus plus one anchor kind". That sentence now reads as one anchor kind for each harvested source, and exactly one resolver owns each kind. The owner's reason: "the source repository is part of a pointer's declared kind". So the origin of a binding holds "by construction and not by a prefix check". Ruling 10 rests on this ruling.

**A backlink from a sibling is for display only.** `headwater explain` on a document in B lists each document in a sibling corpus A that has an edge to it. No check in B fails, warns or changes its result because of A. B reads A only to show information, and never to resolve or to gate, so ruling 3 holds. The owner's reason is that a backlink "lets the agent / upstream know if we are making changes that affect them, without being constrained by them." The rule covers a corpus in the same repository only. It uses the search of ruling 8, and it never reads a corpus that the skip list excludes. #2220 carries the build.

### The measurement

`sh tools/measure/sibling-corpus.sh` measured the two new costs on 2026-12-03. The corpus is this repository on the branch of this record, which is `main` at `39034d423` and this change. It holds 1,077 files under the corpus root and 755 typed documents. Its Markdown under `docs/` is 72.1 MB. The engine is the `dev-release` build of version 0.8.6 from the same tree, on an 18-core host. Each figure is user and system CPU time, the median of 10 warm samples, and each sample is the mean of 10 runs. Five runs of the script on that day, at host loads from 4 to 25, do not agree closely. They printed `route` from 595 to 722 ms and the check from 734 to 784 ms. They printed `explain` from 575 to 637 ms and the export from 577 to 657 ms. The table states the last run, which is the run of a fresh build of this branch. No conclusion of this record depends on where a figure falls in its range. The live read does not exist yet, so the two new costs are proxies.

| What | CPU time | The row of [the performance targets](../spec/engine-architecture.md#performance-targets) |
|---|---|---|
| `headwater route`, with no sibling | 647 ms | route query, < 100 ms |
| `headwater check --strict`, warm, with no sibling | 764 ms | warm check, < 1 s, and commit hook, < 200 ms |
| `headwater explain --json --paths-at-most 20`, with no sibling | 593 ms | edit hook, < 200 ms |
| `headwater export --format json` over this repository, as the proxy for one sibling of this size (1,193 nodes, 1,713 edges, 1.7 MB) | 606 ms | added to each verb that derives |
| the same verb over one profile of a fixture corpus of 2 nodes, as the floor | 1 ms | |
| `headwater route` over this corpus without `docs/probe-runs/` (636 typed documents, 9.6 MB of Markdown) | 192 ms | route query, < 100 ms |
| `headwater export --format json` over the same copy (770 nodes, 1,541 edges) | 171 ms | |
| `git ls-files` for `.headwater/taxonomy.lock`, this repository (4,021 tracked files, 4 locks) | 6 ms | added to each verb that compares schemes |
| the same over a scratch tree of 50,000 files, half of them ignored | 9 ms | |
| `find` with no prune over the same scratch tree | 27 ms | |
| `find` over the cargo target directory of this branch, which held 1,973 files in this run | 3 ms | |

**The search for corpora fits every row.** It costs 9 ms at 50,000 files where it honors what git ignores, and 27 ms where it walks the ignored half too. Both are proxies: an external process does the search, and the engine does it inside one process. The scratch tree holds a third lock under its ignored directory, and only the walk finds it. No ruling says whether the search honors what git ignores. The change that builds the search states that, and the skip list covers a fixture that git tracks in both cases.

**The derivation does not fit, and the base figures are already past their rows.** The export proxy costs about as much as a whole run of `route` or of `explain`. Each of the three is a walk and a resolve of the corpus. It is an upper bound: it also starts a process and writes the artifact. At this size the proxy is 8 ms for each MB of Markdown. With no sibling, `route` is at about six times its budget. The edit hook is at about three times its budget, and the commit hook is at about 3.8 times. The performance targets still state 60 ms for `route` at 444 documents and 193 ms for a warm check at 501. This record states the base figures that it measured, and it does not correct those rows or find the cause.

**The cost of a load follows its bytes more than its document count.** Of the 72.1 MB, 62.5 MB is probe transcripts under `docs/probe-runs/`, and they are 119 of the 755 typed documents. The script runs the same engine over a copy of the corpus without them. That copy holds 636 typed documents and 9.6 MB of Markdown. There, `route` costs 192 ms and the export costs 171 ms. So a corpus with 16% fewer documents and 87% fewer bytes takes 70% off `route`.

**The bytes are not the only cause, and this record does not find where in a load the time goes.** A bisect of `route` over `main` since 2026-09-24 ran on the same day. This record relays it and did not measure it. The bisect built the engine of each commit, and it read 96 ms where `docs/` held 10.5 MB of Markdown. The engine of this branch costs 192 ms at 9.6 MB, so the code is a second cause. A repair of either cause lowers the base figures, and the proxy falls with them. `route` is still past its row without the transcripts, and the rule below does not depend on a repair.

**So the engine derives on demand, and stores nothing.** A route query derives nothing, so a live entry leaves the route row where it is. A check binds anchors, so it derives each sibling that an entry names. At the size of this corpus, one sibling takes a warm check from 764 ms to about 1,370 ms, past the 1 s row. `headwater explain` binds from the lock of the sibling, as a route query does. So the edit hook pays no derivation. It does pay one load of each sibling that points at its corpus, for the backlinks of #2220. At the size of this corpus, one such sibling takes the edit hook's `explain` from 595 ms to 1,192 ms (2026-12-04). A corpus that no sibling points at pays the search and one declaration for each sibling, and the measurement shows no cost for them. [The `headwater explain` contract](../interfaces/headwater-explain.md) states the measurement.

**A stored export is the remedy that this record does not take, and it names the condition that reopens it.** The condition is a reading at a real tier where a warm check is past its row and the derivation is the larger part. Its key is then the lock digest and the tree digest of the sibling, which is the pair that [HW-DR-0123](0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md) names a walk by. The documents of the sibling join the read set, so that a gate sees them move. A tree digest is a walk of its own, so a store does not remove the walk. That is why this record does not take it on a proxy.

## Consequences

**HW-DR-0009 gains an amendment, and its verdict stands.** The amendment states the live form for a corpus in the same repository, and one anchor kind for each harvested source. [Distribution and federation](../spec/distribution-and-federation.md#the-tier-above-a-corpus-harvests-it) and [the glossary](../spec/glossary.md) say the same. The specification marks the live read as built, and the comparison of identifier schemes as decided and not built.

**This record closes one sentence of HW-DR-0099 for corpora in one repository.** The sentence is in its Consequences: "The question opens again when the engine gains a place to compare two locks." That record names two such places. This record takes the first, "an index of the corpora in one tree", which is the search of ruling 8. The second is "a harvest tier that reads two pinned exports". It stays open, and #2221 carries it by adding the identifier schemes to the export file. The Decision of HW-DR-0099 says that "no rule compares identifier schemes across two locks in one tree". That sentence stays true until the change that builds ruling 8 and ruling 9 merges. This record decides the rule and does not say that the rule exists.

**This record narrows one sentence of HW-DR-0125.** The sentence is under *Roots are not corpora*. It reads: "Corpora with separate locks still meet only through `harvests`: another repository, or a vendored corpus beside its host." They still meet only through `harvests`. A corpus in the same repository now has a second form of entry, which reads it live. The next sentence of that record holds unchanged: a reference between two such corpora runs upward and never to a sibling. Its last sentence, "The gap that HW-DR-0099 records stays open for them", holds until ruling 9 is built for corpora in one repository. It holds after that for a pinned export.

**Three obligations of the harvesting tier stay open.** [HW-OBL-0006](../obligations/0006-route-latency-at-a-harvesting-tier-is-unmeasured.md) now carries the base figures and the proxies above. It still owes a reading of `route` at a real tier, which the change that builds the live form can first take. [HW-OBL-0020](../obligations/0020-whether-a-solution-corpus-vendors-each-source-export.md) asks whether a solution corpus copies each source export or points at it. For a source in the same repository the live form points at it. The question stays open for a source in another repository. This record does not touch [HW-OBL-0093](../obligations/0093-whether-a-harvesting-tier-owes-conformance-rules-of-its-own.md).

**The build of the search fixed five points, on 2026-12-04.** The repository file is `.headwater/corpora.yml` at the git top level, with the keys `skip:` and `allow:`. A `skip:` entry is a path from the top level and no glob, and it excludes each corpus at that path or under it. An `allow:` entry names `rule`, the two sides in `between`, `until` and `reason`. `corpus.search.unread` reports a `.headwater/taxonomy.yml` with no lock beside it until its path is on the skip list. It also reports a lock and a repository file that did not read. The run compares nothing with a corpus in no git work tree, with one that git ignores, or with one on the skip list. It reads no other lock there. The search asks git for tracked files and for untracked files that git does not ignore. So the run compares a corpus on the day it is created. The clash rule and `corpus.search.unread` are errors.

**#2221 landed with the search, and the second place of HW-DR-0099 is closed too.** The owner folded it into the same change on 2026-12-04. An export states every identifier scheme of its corpus under every profile, from export version 1.4. The clash rule compares a pin with the tier, with every other pin and with every live sibling. A pin that states no schemes is the error `harvest.pin.schemes_unstated`. The owner ruled that on [#2221](https://github.com/headwater-ai/headwater/issues/2221#issuecomment-7402515319). One relation can list the anchor kind of a pin beside that of a live source. A scheme of the pin can spell a string that the pin does not hold. That string is the miss of the pin, and no other source binds it. HW-DR-0099 says that "no rule compares identifier schemes across two locks in one tree". That sentence is false for the corpora of one repository and for a pinned export at version 1.4. It is true for a vendored corpus that git ignores and for an export below 1.4, and the run reports the second case.

**Four changes build on this record.** #2219 carries two of them: the live form with the routed relation, and the search with the clash rule. #2220 carries the backlink display, and #2221 carries the schemes in the export file. Each new finding is a rule that the standard package declares, so each change that adds one publishes a version of the package. #2220 adds no rule and publishes none. The page that documents `harvests.<name>` owes the live form, the skip list and the routed relation, and it says when to use each form.
