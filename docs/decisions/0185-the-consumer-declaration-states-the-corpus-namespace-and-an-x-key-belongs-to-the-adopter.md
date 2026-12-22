---
id: HW-DR-0185
status: current
status_since: 2026-12-22
summary: "`corpus.namespace` in `.headwater/taxonomy.yml` states the corpus namespace, so a corpus with no local change needs no overlay. A different value in the overlay is refused. The lock records the declared value outside the digest. A top-level key that starts with `x-` belongs to the adopter, and the engine never reads it."
last_verified: 2026-12-22
title: "The consumer declaration states the corpus namespace, and an x- key belongs to the adopter"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0025
    - HW-DR-0145
    - HW-DR-0146
    - HW-DR-0170
  governs:
    - engine/crates/resolve/src/namespace.rs
---

# The consumer declaration states the corpus namespace, and an x- key belongs to the adopter

## Context

A package that several repositories share is one flattened package, and each repository pins it by digest. After that, one line of local configuration is left: the namespace of the repository ([HW-DR-0025](0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md)). Until 2026-12-22 the engine read that line from the overlay alone. So each repository that changed nothing kept an overlay file for one line, and a corpus with no overlay was refused.

The same adopter has a tool of its own, and that tool needs settings beside the declaration. The engine ignores a top-level key of `.headwater/taxonomy.yml` that it does not know. But no page promised that, so a later engine could give a meaning to a key that an adopter already uses. [#2579](https://github.com/headwater-ai/headwater/issues/2579) reports both.

## Decision

**`corpus.namespace` in `.headwater/taxonomy.yml` states the corpus namespace.** The namespace is a fact about the corpus, and `corpus:` already holds the other facts about it. The value is one scalar that is not empty. The engine refuses a null, an empty string, a list and a mapping, and each refusal names the key. The resolver copies the value into each identifier scheme that states none, exactly as it copies the overlay key. A published source still declares no namespace. When a publisher flattens a package, the namespace of its own declaration does not reach that package.

**Two files that state different namespaces are refused.** `taxonomy resolve`, `taxonomy resolve --check` and `taxonomy validate` name both values and both files. The comparison reads the case, so `ACME` and `acme` differ. Two equal values are accepted with no message. A namespace that an overlay gives to one scheme is not a second corpus namespace. It holds for that scheme, and it is never a conflict. Two alternatives were refused:

- **The overlay wins.** An overlay does win over a package. But the two files here belong to one repository, so a difference is a mistake and not a choice. A silent winner puts the wrong prefix on each new document.
- **The declaration wins.** The same mistake is then silent in the other direction.

**The lock records the declared value outside its digest.** A corpus whose declaration states a namespace gets one `corpus_namespace:` line in `.headwater/taxonomy.lock`. This follows the `corpus_roots:` block of [HW-DR-0146](0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md). `taxonomy.lock.stale` compares the line with the declaration, and it reports a value that was added, removed or changed. The digest is the same whichever file states the value, and the lock of a corpus that uses the overlay alone does not change. Two alternatives were refused:

- **The declaration becomes a source of the lock.** Then every edit of it makes the lock stale, and an edit of an adopter's own key is one of them.
- **Nothing is recorded.** Then an edit of the namespace with no resolve passes `check --strict` with the old prefix.

**A named overlay that is absent stays refused.** The `overlay:` line says that a file exists. A corpus with no overlay leaves the line out. The refusal says to restore the file or to remove the line, because a silent pass would drop every override of the file.

**A top-level key that starts with `x-` belongs to the adopter.** The engine never reads the content of such a key in `.headwater/taxonomy.yml`, never warns about it and never refuses it. No later engine gives one a meaning. [Consuming](../spec/distribution-and-federation.md#consuming) states this contract and its three limits. Three alternatives were refused:

- **One fixed key.** Two tools of one adopter would then share one key.
- **A promise for every unknown key.** The engine could then never report a misspelled key, and it could never add a key of its own.
- **A second loader for these keys.** The file must load as one YAML document. A block scalar already carries any text.

Compose and OpenAPI use the same prefix for the same purpose, so a reader can know the form already.

**What opens this again.** The conflict rule opens when a corpus has a reason to state two different values. The `corpus_namespace:` line opens when the lock format changes for another reason, because the value can then go under the digest. The `x-` contract opens only before the first release that carries it. After that release, an adopter relies on it, and a change breaks that adopter. The owner ruled for the `x-` prefix on 2026-12-22 ([#2579](https://github.com/headwater-ai/headwater/issues/2579)).

## Consequences

- A repository that takes a shared package and changes nothing keeps one Headwater file of its own: the declaration, with the namespace in it.
- The setup steps that `init`, `vendor`, `check` and `resolve` print name the declaration and not the overlay ([HW-DR-0170](0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md)). A corpus with no overlay gets the step too.
- An engine before the release that added the key ignores `corpus.namespace`. Its `resolve` refuses a corpus that uses the key alone. Its `check` reads the lock and passes. The `engine` range of the declaration is the guard.
- A check that reports unknown keys must know `corpus.namespace` and must pass over each top-level `x-` key.
- The tutorial still shows the overlay key, because it shows a published engine. The overlay key keeps its meaning.
