<!-- SPDX-License-Identifier: Apache-2.0 -->

# The starter kit, and why it selects these three bundles

You are reading the prose that ships with `headwater/standard` and with every package flattened from it. It explains one recipe: `starter`, which selects `design-spec`, `evidence-and-obligation` and `decision-record` over the base taxonomy.

It is written for the adopter who answers nothing. If you know which bundles you want, take `headwater/standard`, name them in `.headwater/taxonomy.yml`, and stop reading here.

## Why a starter kit exists at all

The base package is minimal on purpose. It is derived from the invariant core rather than chosen, and it is small so that every bundle over it can be add-only. An add-only overlay carries no `remove`, so any subset of bundles resolves and the publisher can prove that once per release rather than per adopter.

That is a good property and it is a bad first experience. An adopter who resolves the base alone gets a taxonomy that admits a governed document, a state, an identifier and a relation, and that says nothing about what their organization writes. The blank schema is the first-run problem, and the starter kit is the answer to it.

So there are two artifacts and they answer opposite requirements. The base has to be minimal. The starter has to be opinionated. Nobody is expected to run the base bare.

## What each bundle gives you

**`design-spec` — a series of parts that states one design.** It declares the `design_spec` kind, and it names each part by its title, so `docs/spec/check-layer.md` is an address a reader can cite and reach. A part names the parts it builds on with the `builds_on` relation, and that relation gives the series its reading order. It also declares `decision_register` and `obligation_register`, the `review_prompt` and `review_record` pair, the `spec_series` and `reviews` shelves, and the `applied_in`, `assesses` and `cites_evidence` relations. Take it if your organization writes anything that reads in order: an architecture document, a protocol, a set of internal specifications.

**`evidence-and-obligation` — the two reader intents that connect a claim to what stands behind it.** It declares the `evaluation` kind and the `evaluations` shelf, the `evidence` and `obligation` purposes, and one voice regime. It is small on purpose. The two purposes are the addresses that the other two entries name, which is why it is not optional beside them, and the `evaluation` kind is where a measurement lives that a claim can cite.

**`decision-record` — one decision per document, with the argument beside it.** It declares the `decision` kind and the `obligation_record` kind, the `obligations` shelf, the `waiting_on` facet that says what a record is waiting for, the identifier scheme that numbers a record, and the `discharges` relation that closes one. Take it if your organization already writes architecture decision records, or wants to.

**How the three fit together.** A decision states a ruling, an obligation record states what the ruling left unpaid, an evaluation is the measurement that pays it, and a specification part is what the whole argument is about. The relations that carry that arc are split across the three entries, which is why the selection is a set rather than a menu.

## Why these three and not another three

**They are the selection this package's own publisher runs.** The repository that maintains `headwater/standard` resolves exactly `design-spec`, `evidence-and-obligation` and `decision-record` over the base, and it checks its own corpus against the result on every commit. The starter is not a designed set. It is the one set that has been run in anger, offered to you as a starting guess.

Say that plainly, because the alternative is worse. The obligation record `HW-OBL-0018` in that corpus states that the bundle set is a guess about how adopters cluster, and that no adopter has revised it. This page is the same admission, addressed to the first adopter who might.

**They do not decompose.** `design-spec` and `decision-record` both between them name purposes, kinds and a voice regime that `evidence-and-obligation` declares. A selection of the first two without the third leaves seven dangling names, and referential integrity refuses it before a lock is written. So the three arrive together whether you take the recipe or copy the list.

**Six bundles this recipe leaves out, and when to add one.** `standards-spec` is the internal-standard ladder: a standard that binds many components, a functional specification for what one component does, and a technical specification for how it is realized. `brd-prd` is the requirements handoff, a business requirements document and a product requirements document. `diataxis` sorts end-user documentation into tutorial, how-to guide, reference and explanation, as one `reader_mode` facet over kinds a corpus already has. `diataxis-site` makes the same four modes the concrete kinds of a documentation site. `requirement-verification` links a requirement, the acceptance criterion that settles it and the verification that applies it. `operations` is for a person who operates a running system: a playbook says what an alert means and what to do, and a runbook gives the steps of one operation. Each is a real tradition, and each answers a question the starter should not answer for you.

## The two ways to take this

**Take the flattened package.** Pin `headwater/starter` in `.headwater/taxonomy.yml`, name no bundles, and you get one complete taxonomy with the three selections already resolved into it. Your upgrades then arrive as new releases of `headwater/starter`. A selection against it is refused rather than ignored, because a flattened package ships no bundle directory.

**Take the recipe inputs.** Pin `headwater/standard`, and write `bundles: [design-spec, evidence-and-obligation, decision-record]` yourself. You now own the selection: drop one, add `standards-spec`, and advance the source package when you choose rather than when the starter's publisher does.

The two forms differ in who owns the upgrade and in nothing else the engine reads. Neither one forks you from the base, because a bundle is an overlay and customization is always by overlay.

## What is on from the first run

**The style of your prose.** From version 6.0.0, the base binds its `default` language regime on `governed_document`. Every kind that inherits from that one takes the binding, and so does a kind that you declare with `is_a: governed_document`. A kind with no `is_a` inherits nothing, so write `language: default` on it if you want it read.

| `headwater check` reports | severity | the overlay that turns this one off, under `add:` |
|---|---|---|
| a sentence past 25 words | warning | `regimes.language.default.exempt: [sentence_length]` |
| a semicolon in running prose | warning | `regimes.language.default.exempt: [semicolon]` |
| a contraction | error | `regimes.language.default.exempt: [contraction]` |
| a British spelling | error | `regimes.language.default.exempt: [spelling]` |
| one of 39 retired terms: 11 filler words such as "simply", and 28 wordy phrases such as "prior to" | error for the 14 phrases whose shorter form always means the same, and warning for the rest | no `exempt` name. See below |

An error fails `headwater check --strict`, and `headwater check --fix` writes the correction where it needs no judgment. A new document from `headwater new` gives none of these findings. An existing tree of documents gives many.

To turn all of it off, put this in your overlay:

```yaml
remove: [kinds.governed_document.language]
```

To turn it off for one kind, bind that kind to a regime that checks nothing. This example does it for the decision kind:

```yaml
add:
  regimes.language.unchecked: {tag: en-US, controlled: none}
  kinds.decision.language: unchecked
```

To turn the retired terms off and keep the four checks, write `remove: [regimes.language.default.retired_terms]`. To turn one term off, copy its whole entry from the package into `remove_from:` at `regimes.language.default.retired_terms`. Run `headwater taxonomy resolve` after each change.

**A rule file for your AI agent.** The base writes one small file for each document that governs code, in the form that your agent tool reads. The file points at the document. Nobody measured its effect on an agent. A corpus where no document has a `governs` edge gets no file. [The contract of `headwater generate`](https://github.com/headwater-ai/headwater/blob/main/docs/interfaces/headwater-generate.md#agent-rules-by-default) gives the overlay that turns it off.

## What this kit does not decide for you

**Your identifier namespace.** No package can hold it. A package that named one would give the same namespace to every corpus that adopts it, and a stand-in such as `repo` names nobody. It is the one value the first-run interview asks for and no bundle supplies.

**Your own writing rules.** The kit reads your prose against one short set of rules, which [the section above](#what-is-on-from-the-first-run) gives. A regime of your own replaces that set. Add it under `regimes.language.<name>`, then tell it which prose to read. A regime has two routes to prose. The first route is a kind: add one `kinds.<kind>.language: <name>` line for each kind that the regime covers. A kind answers to one regime, so the rules of the base no longer read a kind that names yours. The second route is `outside_root`: a list of path patterns on the regime, at `regimes.language.<name>.outside_root`. Each pattern resolves against the repository root, not the corpus root. Use it for front-door prose that sits outside the corpus root and that no kind can reach, for example your root `README.md`. A pattern that matches a path inside the corpus root is refused, because placement gives that path a kind. A path on this list is not a document, so it needs no front matter. Only three rules read it: controlled language, retired terms and source form. A regime that no kind binds and that lists no path is read by nothing.

**What your documents are actually about.** Every bundle here models a tradition of writing, and none of them models your subject. The parts that carry your organization's own vocabulary belong in your overlay, and a day-thirty measurement of what you actually wrote is worth more than a day-one guess.
