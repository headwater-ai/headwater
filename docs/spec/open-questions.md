---
"headwater:generated": "shelf_sections. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
id: HW-REG-open-questions
doc_type: decision_register
title: Open questions, closed and redirected
status: superseded
status_since: 2026-08-11
summary: "One heading for each document on the `decisions` shelf, so that a citation naming one of them resolves in this file."
last_verified: 2026-08-11
relations:
  superseded_by:
    - HW-REG-open-obligations
---

# Decision records

The documents on this shelf, in the reading order this corpus derives. Each heading below is the name that the document declares, so a citation of a heading is a citation of a document.

## 1 — Implementation language

[HW-DR-0001](../decisions/0001-implementation-language.md) — The language is Rust, with a WebAssembly build of the same crate for editor and browser embedding.

## 2 — Schema format

[HW-DR-0002](../decisions/0002-schema-format.md) — YAML 1.2 is the concrete syntax, and Headwater owns the schema language, the reference sublanguage, the overlay language and the meta-schema.

## 129 — init and infer are two verbs over one overlay shape, and no merged command is built

[HW-DR-0129](../decisions/0129-init-and-infer-are-two-verbs-over-one-overlay-shape-and-no-merged-command-is-built.md) — `headwater init` and `headwater infer` are two verbs over one overlay shape, and no merged command is built. `init` writes the overlay skeleton from the interview, and `infer` reads the tree and emits the fragment, the misfit report and the adoption payload. The owner ruled it on 2026-11-25.

## 3 — How much of the default taxonomy ships in the box

[HW-DR-0003](../decisions/0003-how-much-of-the-default-taxonomy-ships-in-the-box.md) — The base package is minimal and derived from the core, and optional content ships as add-only bundles.

## 101 — The new command writes no far half of a symmetric relation and no state on a supersedes target

[HW-DR-0101](../decisions/0101-new-writes-no-far-half-of-a-symmetric-relation-and-no-state-on-a-supersedes-target.md) — A scaffold edits no target of a symmetric relation. A far half in a live target reads as a live document that rests on a draft. It sets no supersedes state, which check --fix writes. (asserted, and no human has accepted it)

## 86 — A reciprocal half is owed once its writer leaves its initial state

[HW-DR-0086](../decisions/0086-a-reciprocal-half-is-owed-once-its-writer-leaves-its-initial-state.md) — While a draft holds the only half of a required pair, nothing is owed. The far document owes its half once the draft is promoted. (asserted, and no human has accepted it)

## 4 — Relation storage

[HW-DR-0004](../decisions/0004-relation-storage.md) — Front matter is authoritative, and a relation instance is an object rather than a pointer.

## 5 — Voice checking depth

[HW-DR-0005](../decisions/0005-voice-checking-depth.md) — Voice checking stays lexical, with a curated pattern set, a per-category posture and a reasoned escape hatch.

## 6 — Where the corpus graph lives at rest

[HW-DR-0006](../decisions/0006-where-the-corpus-graph-lives-at-rest.md) — The graph never rests. Every run rebuilds it, and no derived artifact is canonical for anything.

## 7 — Scope of the MCP surface

[HW-DR-0007](../decisions/0007-scope-of-the-mcp-surface.md) — Three classes of tool, and a landed write never ships.

## 8 — Probe cost and cadence

[HW-DR-0008](../decisions/0008-probe-cost-and-cadence.md) — A probe is a document with a declared expectation, and cadence follows the purpose of the run.

## 127 — A harvests entry reads a corpus in the same repository live, and every corpus in a repository is checked for an identifier clash

[HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md) — A harvests entry can name a corpus in the same repository and one of its exports. The engine reads that corpus live, with no committed file and no digest. One relation can point into several live sources, and the identifier picks the source. Every corpus under the git top level is compared for an identifier clash, which is an error. No derived export is stored. (asserted, and no human has accepted it)

## 125 — A monorepo is one corpus whose declaration lists several roots under one lock

[HW-DR-0125](../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) — A monorepo with one documentation set per service is one corpus, with one lock and one graph. Its declaration lists the roots under corpus.roots. A link between two roots is an ordinary link, and one claim store keeps identifiers unique. Separate corpora with separate locks still meet only through harvests. (asserted, and no human has accepted it)

## 99 — A namespace does not keep two corpora apart, and no rule compares identifier schemes across two locks

[HW-DR-0099](../decisions/0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md) — Two corpora in one tree, or a vendored corpus beside its host, can mint one identifier, because one namespace plus a literal can spell another. The engine loads one root and one lock, so no rule compares schemes across two locks. An adopter picks namespaces that no pattern can spell from another, or resolves a scratch overlay that declares both corpora's schemes. (asserted, and no human has accepted it)

## 9 — Multi-repository corpora

[HW-DR-0009](../decisions/0009-multi-repository-corpora.md) — A repository holds one or more corpora, the tier above harvests pinned exports, and no merged graph exists.

## 10 — Naming

[HW-DR-0010](../decisions/0010-naming.md) — The name is Headwater, capitalized in prose and lower case as an identifier.

## 11 — License and distribution posture

[HW-DR-0011](../decisions/0011-license-and-distribution-posture.md) — Apache-2.0 for the engine, the library, the base package and the bundles, ratified by the owner on 2026-08-11.

## 12 — Migration path for an existing corpus

[HW-DR-0012](../decisions/0012-migration-path-for-an-existing-corpus.md) — Adoption is a migration from no taxonomy, and `headwater infer` computes the adoption payload.

## 13 — LinkML and SHACL as substrate

[HW-DR-0013](../decisions/0013-linkml-and-shacl-as-substrate.md) — Headwater owns the language, emitters never chain, and LinkML is the last of six siblings.

## 14 — Discovery surface

[HW-DR-0014](../decisions/0014-discovery-surface.md) — The corpus descriptor is a generated projection at `.headwater/corpus.json`, and registration went to Q16.

## 15 — A synthesized content tier

[HW-DR-0015](../decisions/0015-a-synthesized-content-tier.md) — Every document carries a warrant from a closed set of four, and `asserted` content is admitted with limits.

## 78 — A recorded terminal demonstration may show a frozen number behind a recorded-on-date marker

[HW-DR-0078](../decisions/0078-a-recorded-terminal-demonstration-may-show-a-frozen-number-behind-a-recorded-on-date-marker.md) — The owner relaxed principle 11 for one asset. A front-page recording may show a number a live run does not produce, if a recorded-on-<date> marker stands beside it. Nothing compares that number against a later run.

## 61 — How a recorded terminal demonstration is held against a run

[HW-DR-0061](../decisions/0061-q61-how-a-recorded-terminal-demonstration-is-held-against-a-run.md) (superseded) — A recorded terminal demonstration is a figure under principle 11 of the vision and scope. It may show only the tutorial's scratch corpus, where a blocking step already holds every printed output against a run. (asserted, and no human has accepted it)

## 97 — A figure on a hand-built page is measured when the site is published, and the committed page carries none

[HW-DR-0097](../decisions/0097-a-figure-on-a-hand-built-page-is-measured-when-the-site-is-published-and-the-committed-page-carries-none.md) — The pages under site/ commit every data-figure element empty. A CI job on each push to main measures the figures into the assembled copy and deploys it with wrangler. Two pull requests that add documents merge without a conflict on the pages.

## 39 — How a figure reaches a hand-built page

[HW-DR-0039](../decisions/0039-q39-how-a-figure-reaches-a-hand-built-page.md) (superseded) — The interpolating form that HW-DR-0037 admits runs before the commit rather than after it, and a script writes every figure on a hand-built page from a run.

## 50 — Where the visual register of the hand-built pages lives

[HW-DR-0050](../decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md) — The hand-built pages read as a specification rather than as a product page, and one file holds the color tokens and type stacks that carry it. A script writes that file into each hand-built page before the commit, because the content policy of those pages admits no linked stylesheet, and the generated half links the same file because its own policy admits one. (asserted, and no human has accepted it)

## 107 — The process shelves stay published, in a labeled section of the site that a search engine does not index

[HW-DR-0107](../decisions/0107-the-process-shelves-stay-published-in-a-labeled-section-of-the-site-that-a-search-engine-does-not-index.md) — The process shelves stay on the published site, in their own labeled section that carries a robots noindex. One `sections` member of `site_nav` declares the section, and dropping the pages was refused because public pages cite them (asserted, and no human has accepted it)

## 37 — Which parts of the site are hand-built and which are a projection of this corpus

[HW-DR-0037](../decisions/0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) — Everything under `site/` is hand-built and the corpus is the generated projection. A hand-built page states no figure a person typed, except that the home page may state a figure that it copies or computes from a committed evaluation that it links. Nothing checks either rule.

## 16 — Public presence

[HW-DR-0016](../decisions/0016-public-presence.md) — Registration needs a channel with an obliged reader, a directory of corpora is refused, and the site is a projection of this corpus.

## 17 — Governed access and the solution layer

[HW-DR-0017](../decisions/0017-governed-access-and-the-solution-layer.md) — The serving boundary is the export step of each publishing corpus. A profile filters for an audience, and Headwater has no principals.

## 18 — Recording adjudicated disagreements

[HW-DR-0018](../decisions/0018-recording-adjudicated-disagreements.md) — The edge does not become a node. An adjudication is a decision document that carries `overrides`.

## 19 — Inbound integration: an external system of record

[HW-DR-0019](../decisions/0019-inbound-integration-an-external-system-of-record.md) — Imported content is `transcribed` against a committed pin, and an imported edge carries full weight from the first release.

## 20 — Where scent lives

[HW-DR-0020](../decisions/0020-where-scent-lives.md) — An optional source-owned cue sits on a relation instance, graded against the alternatives in view at the point of decision.

## 21 — Terminological succession, and validity under merge

[HW-DR-0021](../decisions/0021-terminological-succession-and-validity-under-merge.md) — A retired-term lexicon sits in the language regime, and a verdict reports the read set that a merge may void.

## 75 — The vendor verb may take a location, and the fetch lives only in a crate the checking loop never links

[HW-DR-0075](../decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) — `headwater taxonomy vendor` may accept a location, ruled yes with a boundary. The fetch lives in a crate only the CLI links, so the checking loop's crates keep the no-socket property that serves it.

## A package version is read as SemVer 2.0.0, and a pre-release satisfies only a range that names one

[HW-DR-0157](../decisions/0157-a-package-version-is-read-as-semver-2-0-0-and-a-pre-release-satisfies-only-a-range-that-names-one.md) — A package version is read as SemVer 2.0.0 in full, with its precedence. A pre-release such as `5.10.1-acme.1` satisfies a range only when a comparator names a pre-release of the same three numbers. Cargo and npm share that rule. (asserted, and no human has accepted it)

## 130 — Every change to a published package takes a new version, and one version names one digest

[HW-DR-0130](../decisions/0130-every-change-to-a-published-package-takes-a-new-version-and-one-version-names-one-digest.md) — Every change to a published package takes a new version, and one version names one digest. The owner ruled it on 2026-09-29. `taxonomy.pin.diverged` and the divergence report of `vendor` show a breach, and neither `publish` nor `vendor` refuses one.

## 22 — The integrity posture of a published package

[HW-DR-0022](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md) — A package digest checks a fetched artifact against a pin that a person committed, and it is never a signature. The in-house SHA-256 is held against a second implementation rather than replaced by a dependency. (warrant `proposed` is not one of the four values, so no acceptance is read from it)

## 23 — The engine lint floor

[HW-DR-0023](../decisions/0023-the-engine-lint-floor.md) — A published Rust guideline set is not installed as a skill, because a skill carries no rule of its own. Twenty-two lints are declared once in the workspace manifest, and each was chosen by measuring the corpus rather than by adopting a list.

## 24 — Readability, and what a sweep can be asked about

[HW-DR-0024](../decisions/0024-q24-readability-and-what-a-sweep-can-be-asked-about.md) — Readability is not a sweep class and gets no verb, because every class of a sweep names two things that do not fit and a readability finding names one. A source file is not a slice member, because admitting one degrades the membership refusal for every class.

## 25 — Where the namespace goes in an identifier, and who declares it

[HW-DR-0025](../decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md) — The namespace opens every identifier, and a published source declares no namespace at all, because any constant it wrote would be minted by every adopter of it at once.

## 26 — Whether terminality belongs to a state, or to a state and a regime

[HW-DR-0026](../decisions/0026-q26-whether-terminality-belongs-to-a-state-or-to-a-state-and-a-regime.md) — Terminality stays a property of a state alone, because the per-regime reading is available at both call sites and costs the deferral that keeps one defect one finding. No published tradition wants the collision, and two that met it minted a second state name.

## 27 — Whether a decision record is governed prose

[HW-DR-0027](../decisions/0027-q27-whether-a-decision-record-is-governed-prose.md) — A decision record is governed prose, and the overlay binds the house language regime to it. The shelf carries a prose problem rather than a quotation problem, and collapsing all 37 inline quotations moves 64 findings to 63.

## 28 — Whether an evaluation is governed prose

[HW-DR-0028](../decisions/0028-q28-whether-an-evaluation-is-governed-prose.md) — An evaluation is governed prose, and the overlay binds the house language regime to it. The shelf carries 432 advisory findings, and the measurement that explains them is whether a rule was reading the prose when it was written rather than who wrote it.

## 73 — A verification is a kind, and its identity is minted rather than found in the code that cites it

[HW-DR-0073](../decisions/0073-a-verification-is-a-kind-and-its-identity-is-minted-rather-than-found-in-the-code-that-cites-it.md) — A verification takes a minted document identifier, because a rename must not break the link and one criterion may be proved in several repositories. The anchor option loses that identity, and it would also be blind to the participation expectation until #855 lands.

## A governs edge can end at a region of a file that the engine's own headwater:region markers bound

[HW-DR-0126](../decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md) — A `source-tree` target `path#name` ends at the lines between the engine's own `headwater:region name` and `headwater:endregion name` markers, read in any language. Its digest covers those lines alone, it is a node apart from the file, and no existing stamp moves. (asserted, and no human has accepted it)

## 74 — A code path anchor is a pattern over the tree, and it binds when the pattern matches at least one entry

[HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) — A `code_path` anchor is a pattern in the shelf language or a list of them, and a bare path matches one entry. An edge binds when every pattern matches at least one entry, and a query matches a path against the patterns.

## 141 — A configured path is judged by where its symbolic links lead, and one that leads out of the repository is refused

[HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md) — The readers follow every symbolic link on the literal part of a corpus root, a shelf path or a projection output. They refuse a path that leads out of the repository through a link. A dangling link is judged by its text, and a loop is refused. The owner ruled it on 2026-12-07. (asserted, and no human has accepted it)

## 84 — A language rule reaches front-door prose outside the corpus root, and no other rule does

[HW-DR-0084](../decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md) — A language regime lists the paths outside the corpus root that it binds, and only the three language rules read them. Such a path is not a document, so no facet, voice, link or relation rule reaches a README. (asserted, and no human has accepted it)

## 149 — A shelf may declare a comment form, and a file on it that is not Markdown carries its front matter in a comment header

[HW-DR-0149](../decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md) — A shelf may declare `comment: hash` or `comment: double_dash`. A file on that shelf that is not Markdown is then a document, and a comment header at its top holds its front matter. A sidecar file was refused. (asserted, and no human has accepted it)

## 29 — Whether a corpus root may contain code, and what an interface contract may reach

[HW-DR-0029](../decisions/0029-q29-whether-a-corpus-root-may-contain-code-and-what-an-interface-contract-may-reach.md) — The corpus root stays `docs`, because a path is corpus content only where a file with no front matter is a defect, and 185 of the 186 Markdown files under `engine/` exist to be defective. An interface contract lives inside the root and reaches a crate by a `governs` edge that binds on existence alone.

## 119 — A kind requires a facet while another facet holds a named value

[HW-DR-0119](../decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md) — A kind names a facet it owes only while another facet holds one value, under `facets.require_when`. An obligation record owes `waiting_on` while it is `current` and not after it is `discharged`. (asserted, and no human has accepted it)

## 30 — Whether what an obligation waits on is a state or a property, and how many values it takes

[HW-DR-0030](../decisions/0030-q30-whether-what-an-obligation-waits-on-is-a-state-or-a-property-and-how-many-values-it-takes.md) — What an obligation waits on is a state and not a property, and the closed set holds four values. A required `waiting_on` facet on `obligation_record` takes `ruling`, `build`, `measurement` or `adopter`, and the decision-record bundle declares it.

## 31 — Whether this repository becomes public, and when

[HW-DR-0031](../decisions/0031-q31-whether-this-repository-becomes-public-and-when.md) — This repository is public. The owner set 2026-09-08 and opened it on 2026-09-06, and the record stops each run from raising the schedule.

## 32 — Which test the self-audit label states

[HW-DR-0032](../decisions/0032-q32-which-test-the-self-audit-label-states.md) — The `self-audit` label states the reader test and not the provenance test. How a finding was found is not the test, and the only question is whether a reader outside this repository is better off.

## 33 — Whether the command line is derived, and who a flag belongs to

[HW-DR-0033](../decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md) — `clap` derives the command line for 17 lock entries, and a flag belongs to the verb that reads it rather than to the binary.

## 34 — Whether acceptance means merged to main, and what an agent may write before that

[HW-DR-0034](../decisions/0034-q34-whether-acceptance-means-merged-to-main-and-what-an-agent-may-write-before-that.md) — Acceptance is the merge onto main. A provenance block on an unmerged branch is a proposal, so an agent may write `accepted_by` there, and stop rule 5 binds main rather than the byte.

## 35 — Whether one requirement kind holds an imported requirement and an authored one

[HW-DR-0035](../decisions/0035-q35-whether-one-requirement-kind-holds-an-imported-requirement-and-an-authored-one.md) — The `requirement` and `acceptance_criterion` kinds serve the authored population alone. A transcribed requirement is a marked file that answers no contract, so a separate kind with an empty contract carries the imported case.

## 117 — The specification series names a part by its slug and carries no sequence

[HW-DR-0117](../decisions/0117-the-specification-series-names-a-part-by-its-slug-and-carries-no-sequence.md) — headwater/standard 5.0.0 deletes the sequence facet. A part of the specification series is named by its slug, a citation names a part by a title link, and the sidebar lists the series in the reading order that builds_on gives. The four-digit identifier shelves keep their numbers. (asserted, and no human has accepted it)

## 108 — The site sidebar lists a shelf in path order, and the shelf index keeps the reading order

[HW-DR-0108](../decisions/0108-the-site-sidebar-lists-a-shelf-in-path-order-and-the-shelf-index-keeps-the-reading-order.md) — The site sidebar lists the documents of a shelf in path order, which is numeric order on a numbered shelf. A shelf that the site_nav precedence key names keeps the reading order. The shelf index keeps the derived reading order. (asserted, and no human has accepted it)

## 36 — Which of MkDocs, Docusaurus, or Astro this corpus emits navigation for, and why

[HW-DR-0036](../decisions/0036-q36-which-of-mkdocs-docusaurus-or-astro-this-corpus-emits-navigation-for-and-why.md) — MkDocs is the pick. Its `nav:` is data and not code, and Astro has no native nav format to emit at all.

## 38 — Which link relation a rendered page carries to the served corpus descriptor

[HW-DR-0038](../decisions/0038-q38-which-link-relation-a-rendered-page-carries-to-the-served-corpus-descriptor.md) — A rendered page points at the served descriptor with `rel="describedby"`, because the IANA registry carries that token and the Headwater extension address answers 404.

## 40 — Whether extends, bundle, requires and an overlay's taxonomy key are a mechanism or a label

[HW-DR-0040](../decisions/0040-q40-whether-extends-bundle-requires-and-an-overlay-s-taxonomy-key-are-a-mechanism-or-a-label.md) — Three keys of the family are a label rather than a mechanism. HW-DR-0095 made `requires` a mechanism for one purpose, which is an add into the keys of the entry it names.

## 41 — Whether Vale becomes a declared regime backend

[HW-DR-0041](../decisions/0041-q41-whether-vale-becomes-a-declared-regime-backend.md) — Vale does not become a declared regime backend, and its findings are not translated into this engine's Finding shape. It stays where the vision and scope already puts it, composable alongside, because four structural mismatches answer Q24's reopening condition a second time.

## 42 — What "one screen" means for the first help screen

[HW-DR-0042](../decisions/0042-q42-what-one-screen-means-for-the-first-help-screen.md) — "One screen" is retired as a claim about a terminal and replaced by a claim about content. The first screen carries one line per entry, and the ceiling that follows from it is 68 lines.

## 43 — Whether a refusal under `--json` is a JSON document

[HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) — A refusal is an English sentence on standard error and never a JSON document, because `--json` names the shape of an artifact and moves no stream and no grammar.

## 44 — Whether bundles decompose into capabilities and assemblies compose practices

[HW-DR-0044](../decisions/0044-q44-whether-bundles-decompose-into-capabilities-and-assemblies-compose-practices.md) — Design-spec's evaluation kind and its two purposes move to a new evidence-and-obligation bundle, so decision-record stops requiring the whole specification tradition.

## 45 — Coloring the CLI, and where the banner goes

[HW-DR-0045](../decisions/0045-coloring-the-cli-and-where-the-banner-goes.md) — Color is sensed per stream and off by default in a pipe, and turned off everywhere by `--no-color` or `NO_COLOR`. A new masthead banner prints on the root help screen alone, off by `--no-banner` or `HEADWATER_NO_BANNER`.

## 46 — Migrating from-version carries a semver and a release digest, kept as separate fields

[HW-DR-0046](../decisions/0046-migrating-from-version-carries-a-semver-and-a-release-digest-kept-as-separate-fields.md) — `adoption.from` is a pair, a semver and the release digest that was pinned when the migration began, and never a hash of the two.

## 48 — The served sitemap is derived from the served directory

[HW-DR-0048](../decisions/0048-the-served-sitemap-is-derived-from-the-served-directory.md) — The sitemap a reader gets is derived from the directory that is served, by one walk that both halves call. Nobody types a page list, and the assembled directory is the only place the union exists. (asserted, and no human has accepted it)

## 47 — How the two halves of the site share one host

[HW-DR-0047](../decisions/0047-how-the-two-halves-of-the-site-share-one-host.md) — One directory holds both halves of the site, composed by `tools/site/assemble-site.sh` with the hand-built half last. The Cloudflare Workers Builds build command runs that script, which puts a build on the deploy path for the first time. (asserted, and no human has accepted it)

## 77 — The consumer surface is what an adopter receives, runs and must have installed, and it is a closed and declared list

[HW-DR-0077](../decisions/0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md) — An adopter needs the binary, a data-only package, Git, `sh`, `curl`, `tar`, eight POSIX utilities, the four APT programs and, on Windows, five PowerShell cmdlets, and nothing else. Every other program reaches Headwater through a verb that the binary configures on request, and no adopter-facing page instructs this repository's own tooling.

## 49 — A corpus-wide fold is derived and never stored

[HW-DR-0049](../decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md) — A recorded artifact holds one record per entity and derives every total, because two branches that each add one document write the same new total and a merge takes it without a conflict.

## 51 — What licenses a term into the public glossary, and what licenses a sixteenth

[HW-DR-0051](../decisions/0051-q51-what-licenses-a-term-into-the-public-glossary-and-what-licenses-a-sixteenth.md) — A term reaches the public glossary because it recurs in the visitor-facing pages of the site, and for no other reason. The tutorial and the glossary itself are not sources, and the specification glossary answers to a different reader. (asserted, and no human has accepted it)

## 52 — A document is proposed at the state it will hold, and the merge activates it

[HW-DR-0052](../decisions/0052-a-document-is-proposed-at-the-state-it-will-hold-and-the-merge-activates-it.md) — A settled decision carries the status current, not draft, in its pull request. An author writes the state a document will hold once it merges, and the merge activates it. The state facet answers to the merge, the way HW-DR-0034 made the warrant facet answer to it.

## 145 — An assembly overlay is a hub layer that may add, override and remove, and it applies after every bundle it selects

[HW-DR-0145](../decisions/0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md) — An assembly overlay is the hub layer. It may add, override and remove at any address. It applies after the base and every selected bundle, in the order of the adopter's overlay. Each repository pins the flattened package that publish --assembly writes, and it writes one overlay. The owner ruled it on 2026-12-08. (asserted, and no human has accepted it)

## 53 — A package manifest declares no selection, a recipe declares one, and a flattened manifest records provenance

[HW-DR-0053](../decisions/0053-a-package-manifest-declares-no-selection-a-recipe-declares-one-and-a-flattened-manifest-records-provenance.md) — A manifest says what a package carries, a recipe says what a composer selected, and a flattened manifest records where it came from. Three enforcement points already hold the split, and this record names it as a rule rather than as specification prose. (asserted, and no human has accepted it)

## 54 — The upper bound of a reconcile-first allocator is the corpus and a claim store

[HW-DR-0054](../decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md) — A tree holds no concurrency, so two branches mint one number in silence. A claim store of one file for each identifier makes the two branches meet, and the rule that already reports a duplicate then fires on the branch. (asserted, and no human has accepted it)

## 55 — A hook reads a wire format through the engine and not through an interpreter

[HW-DR-0055](../decisions/0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md) — A harness payload is read by a verb of this engine rather than by an interpreter a session does not otherwise require. The verb answers nothing about a corpus, which is what puts it outside the term that forbids a hook verb. (asserted, and no human has accepted it)

## 56 — A language regime reaches prose through a kind, so the starter kit's doctrine carries the writing profile

[HW-DR-0056](../decisions/0056-a-language-regime-reaches-prose-through-a-kind-so-the-starter-kit-s-doctrine-carries-the-writing-profile.md) — No kind in the base package or in any bundle binds a language regime. A package that set the default value would change nothing, so the doctrine page of the starter kit carries the promise. (asserted, and no human has accepted it)

## 57 — A shelf layout is the second half of what the identifier claim store covers

[HW-DR-0057](../decisions/0057-a-shelf-layout-is-the-second-half-of-what-the-identifier-claim-store-covers.md) — The claim store covers an identifier where the file name does not determine it: a shelf that declares a layout, or a scheme that reconciles

## 58 — A blank facet value is a rule of its own and it reads every string facet

[HW-DR-0058](../decisions/0058-a-blank-facet-value-is-a-rule-of-its-own-and-it-reads-every-string-facet.md) — A declared facet that carries no content is a state that neither the required-facet rule nor the enum rule reaches. A new rule reports it, over every facet a taxonomy types as a string, at error severity. (asserted, and no human has accepted it)

## 59 — A transform over a harness session log is an observed transcript when the log arrives by a channel the model cannot write to

[HW-DR-0059](../decisions/0059-a-transform-over-a-harness-session-log-is-an-observed-transcript-when-the-log-arrives-by-a-channel-the-model-cannot-write-to.md) — A filter that keeps the tool calls of a harness session log and drops every block the model wrote is an outside observation, because the type tag it reads is the harness's and not the model's. The condition is the channel the log arrives by, and a file the session can open is not one. (asserted, and no human has accepted it)

## 60 — The engine's version stays one number, and a build's exact commit is a separate, unwired fact

[HW-DR-0060](../decisions/0060-the-engine-s-version-stays-one-number-and-a-build-s-exact-commit-is-a-separate-unwired-fact.md) — A binary's `--version` keeps naming one number, the `Cargo.toml` version a `requires_engine` range is read against. Which commit built it is a separate fact a build script now captures, kept out of that comparison and not yet on the command line.

## 62 — A refused recording is held by the reliance its state claims, and not by promotion

[HW-DR-0062](../decisions/0062-a-refused-recording-is-held-by-the-reliance-its-state-claims-and-not-by-promotion.md) — A refused transcript fails the run where its state carries the `live` role. A role that says nobody relies on the document leaves the run green. (asserted, and no human has accepted it)

## 63 — Every required facet of a generated document is derived, and the emitter composes the summary

[HW-DR-0063](../decisions/0063-every-required-facet-of-a-generated-document-is-derived-and-the-emitter-composes-the-summary.md) — Nine required facets went unwritten on two generated documents. The engine derives seven from committed bytes, the emitter composes the summary, and the declaration block stays closed at three scalars. (asserted, and no human has accepted it)

## 64 — Whether intent-time routing gains an offline embedding path in shadow mode

[HW-DR-0064](../decisions/0064-q64-whether-intent-time-routing-gains-an-offline-embedding-path-in-shadow-mode.md) — Routing gains the shadow-mode embedding path, amended in four places. The intent hook is the only writer, and the vectors are a cache rather than a generated artifact. The model is pinned rather than committed, and the recorder gains a join key and a liveness fact. (asserted, and no human has accepted it)

## 65 — A relation declares lifecycle_sensitive for itself and a core requirement demands it of a family

[HW-DR-0065](../decisions/0065-a-relation-declares-lifecycle-sensitive-for-itself-and-a-core-requirement-demands-it-of-a-family.md) — The relation-level member and the core requirement are a union: either marks a relation, and the published base marks nothing beyond succession. (asserted, and no human has accepted it)

## 66 — A kind narrows the value set of an enumerated facet, and nothing else can

[HW-DR-0066](../decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md) — A kind states which values of an enumerated facet it means, under `facets.values`. A lifecycle regime, a shelf discriminator and `facets.forbid` each narrow a value set. None of the three reaches a facet with no state machine behind it. (asserted, and no human has accepted it)

## 67 — The vendored package root moves under .headwater and the old root is named in a refusal

[HW-DR-0067](../decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md) — The vendored package root is `.headwater/packages/`, because the old root bought only the visibility of one explainer, and a tree there meets a named refusal. (asserted, and no human has accepted it)

## 166 — An id value is a claimed identifier only where a scheme covers it

[HW-DR-0166](../decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md) — An `id` value is an identifier of the corpus where its kind declares an identifier scheme, or where a declared pattern admits the value. Any other `id`, such as the `index` that a site generator writes, belongs to another tool. The engine keeps it in the index, and the rules that compare identifiers do not read it. (asserted, and no human has accepted it)

## 68 — The front-matter key that carries a minted identifier is id

[HW-DR-0068](../decisions/0068-the-front-matter-key-that-carries-a-minted-identifier-is-id.md) — The front-matter key `id` is the fixed, global name for the value a kind's `identifier: {scheme: …}` facet mints. (asserted, and no human has accepted it)

## 87 — No paragraph limit joins the language rule, because most paragraphs past six sentences hold one topic

[HW-DR-0087](../decisions/0087-no-paragraph-limit-joins-the-language-rule-because-most-paragraphs-past-six-sentences-hold-one-topic.md) — The six-sentence paragraph defect is retired before it lands. 50 of 60 sampled paragraphs past six sentences held one topic, so the count misses what rule 6.5 asks, and no word count replaces it.

## 69 — A paragraph limit counts sentences under the language rule and never words

[HW-DR-0069](../decisions/0069-a-paragraph-limit-counts-sentences-under-the-language-rule-and-never-words.md) (superseded) — No word-length rule joins the check layer. The six-sentence limit of the standard the house regime declares lands as a fifth defect of the language rule, advisory permanently. The paragraph that raised the question is a hand-kept index, and a derived list repairs it where no lexical rule reads it.

## 109 — A task that repeats the declared name of a document names that document

[HW-DR-0109](../decisions/0109-a-task-that-repeats-the-declared-name-of-a-document-names-that-document.md) — A route offers a document whose declared name a task repeats as a run of two or more words. It comes before the purposes and outside the budget. Before this rule, 45 of 133 decision records missed the default five for their own title. (asserted, and no human has accepted it)

## 70 — The matched purposes take turns at a route budget, and each pointer states what reached it

[HW-DR-0070](../decisions/0070-the-matched-purposes-take-turns-at-a-route-budget-and-each-pointer-states-what-reached-it.md) — The purposes a task matches take turns at the route budget, and the kinds of one purpose take turns inside it. Each pointer states the task terms that reached it and its rank in the order by score. No pointer carries a score or a confidence.

## 71 — A route offers a document and never a heading inside it

[HW-DR-0071](../decisions/0071-a-route-offers-a-document-and-never-a-heading-inside-it.md) — A route does not read headings and offers no anchor inside a document. A measured heading surface never reached the taxonomy model or authoring and lifecycle for the task that raised the question. At every threshold, function words reached wrong anchors.

## 72 — The binary is the only interface an adopter must run, and every integration point outside it is declared

[HW-DR-0072](../decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) — An adopter reaches the whole governed loop through the binary. One integration point sits outside it and the list is closed against growth. Git plumbing meets the necessity test, a network fetch left the list under HW-DR-0075, and a verb writes the change manifest.

## 76 — A probe budget prices a run identity fixed before the run, and a committed transcript, and a sweep has neither

[HW-DR-0076](../decisions/0076-a-probe-budget-prices-a-run-identity-fixed-before-the-run-and-a-committed-transcript-and-a-sweep-has-neither.md) — Rules that a budget prices a run identity a probe has and a sweep does not, and names the sweep outside every tier. States where .headwater/probe.yml lives and why. (asserted, and no human has accepted it)

## 79 — Criterion 5 admits naming or extending a core-serving kind, and a facet-only entry ships no templates directory under criterion 2

[HW-DR-0079](../decisions/0079-criterion-5-admits-naming-or-extending-a-core-serving-kind-and-a-facet-only-entry-ships-no-templates-directory-under-criterion-2.md) — A full entry that serves neither core purpose names or extends a core-serving kind, and a facet-only entry ships no templates/ directory. (asserted, and no human has accepted it)

## 80 — the corpus dashboard ships free and self-hosted, with tenant isolation stated as a data-model constraint from day one

[HW-DR-0080](../decisions/0080-q66-the-corpus-dashboard-ships-free-and-self-hosted-with-tenant-isolation-stated-as-a-data-model-constraint-from-day-one.md) — The corpus-staleness dashboard (#505) ships as a free, self-hosted companion tool, with no hosted form now. Its data model carries a corpus identity on every row from day one, so a later hosted form is an addition rather than a rewrite.

## 81 — The hand-authored decision register indexes a subset of the shelf, and stops asserting it supersedes the complete one

[HW-DR-0081](../decisions/0081-the-hand-authored-decision-register-indexes-a-subset-of-the-shelf-and-stops-asserting-it-supersedes-the-complete-one.md) — The hand register keeps a curated selection of headings and drops its `supersedes` edge over the generated register, which stays the complete list. (asserted, and no human has accepted it)

## 82 — The resolved taxonomy is drawn by a verb that prints Mermaid and writes no file

[HW-DR-0082](../decisions/0082-the-resolved-taxonomy-is-drawn-by-a-verb-that-prints-mermaid-and-writes-no-file.md) — `headwater taxonomy graph` prints the resolved taxonomy as a Mermaid flowchart, no projection or export target draws it, and D2 and DOT are equal candidates after it

## 122 — comment-scan reads a citation in the comment syntax of its file, and a test_site scope says where to look

[HW-DR-0122](../decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md) — `comment-scan` reads a `#` comment in a shell, Python or YAML file, and `headwater new` writes `cited_in` onto such a file. The rule `relation.citation.undeclared` proposes the edge for a citation inside the declared `test_site` scope. (asserted, and no human has accepted it)

## 104 — An agent writes governs, traces_to and cited_in through the verb, and the review of its pull request is the acceptance

[HW-DR-0104](../decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md) — `headwater new --relates` writes `governs`, `traces_to` and `cited_in` and refuses a target that binds to nothing. A reviewed pull request accepts each edge (asserted, and no human has accepted it)

## 83 — Governs and traces_to are created by an agent, because a session proposes the line and a person types it

[HW-DR-0083](../decisions/0083-governs-and-traces-to-are-created-by-an-agent-because-a-session-proposes-the-line-and-a-person-types-it.md) (superseded) — The base package declares `created_by: agent` on `governs` and `traces_to`, because no verb writes either edge and a person types the line a session proposes (asserted, and no human has accepted it)

## 85 — A live document that rests on a draft one is reported over every relation, because a draft leaves no record to cite

[HW-DR-0085](../decisions/0085-a-live-document-that-rests-on-a-draft-one-is-reported-over-every-relation-because-a-draft-leaves-no-record-to-cite.md) — A live document with any relation to a draft is a warning, unless the relation writes a state onto its target (asserted, and no human has accepted it)

## 88 — An engine release and a taxonomy release have disjoint tag namespaces and are cut independently

[HW-DR-0088](../decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md) — An engine tag matches v* and a taxonomy tag matches taxonomy/headwater-standard/v*, so neither release waits on the other and requires_engine is the only link. (asserted, and no human has accepted it)

## 89 — A taxonomy release publishes the source at the tagged commit and never ships the vendored copy

[HW-DR-0089](../decisions/0089-a-taxonomy-release-publishes-the-source-at-the-tagged-commit-and-never-ships-the-vendored-copy.md) — The taxonomy release runs taxonomy publish on taxonomy-source/ at the tag and never zips .headwater/packages/, so the artifact and the tag make one claim. (asserted, and no human has accepted it)

## 90 — Each release states in its notes the release digest that a consumer pins

[HW-DR-0090](../decisions/0090-each-release-states-in-its-notes-the-release-digest-that-a-consumer-pins.md) — An engine release and a taxonomy release each print the headwater/standard release.digest in their notes, so an adopter pins it from the tag they downloaded. (asserted, and no human has accepted it)

## 91 — The runner image of the engine release build is written in the workflow because it sets the glibc floor

[HW-DR-0091](../decisions/0091-the-runner-image-of-the-engine-release-build-is-written-in-the-workflow-because-it-sets-the-glibc-floor.md) — release.yml names each runner image and never reads CI_RUNNER, because the image sets the glibc floor that README.md states. The build is --locked. (asserted, and no human has accepted it)

## 92 — The citation comment of AI integration is for an adopter's corpus, and this repository does not practice it on its own code

[HW-DR-0092](../decisions/0092-the-citation-comment-of-spec-5-is-for-an-adopter-s-corpus-and-this-repository-does-not-practice-it-on-its-own-code.md) — The per-identifier citation comment of AI integration is a convention for an adopter's corpus. By the owner's ruling, the code of this repository carries none. Its comments that name an identifier are prose, and the checker does not read them. (asserted, and no human has accepted it)

## 93 — The live account of a domain is its own kind, split on the product and process line, and it draws on the records it cites

[HW-DR-0093](../decisions/0093-the-live-account-of-a-domain-is-its-own-kind-split-on-the-product-and-process-line-and-it-draws-on-the-records-it-cites.md) — explanation and process_explanation state what holds now across one domain, and draws_on reports an account whose source decision ends. (asserted, and no human has accepted it)

## 94 — The APT repository is served from headwater.tools and signed by a subkey the owner's offline key certifies

[HW-DR-0094](../decisions/0094-the-apt-repository-is-served-from-headwater-tools-and-signed-by-a-subkey-the-owner-s-offline-key-certifies.md) — Headwater ships one amd64 Debian package, taxonomy-free, through an APT repository on headwater.tools whose metadata a CI-held signing subkey signs (asserted, and no human has accepted it)

## 95 — One library entry may address the keys of an entry it names in requires, and confluence holds over the dependency order

[HW-DR-0095](../decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md) — An entry that names another in requires may add into its keys, and the adopter's overlay may override or remove what a bundle adds. Every other pair still commutes only over disjoint leaves. (asserted, and no human has accepted it)

## 96 — Harper does not become part of the engine now, and Q41 stands

[HW-DR-0096](../decisions/0096-harper-does-not-become-part-of-the-engine-now-and-q41-stands.md) — harper-core found 0 real errors in 187 hand-read findings on 25 documents of this corpus. So the engine does not link it now, Q41 stands, and a stated precision bar or an adopter request reopens it. (asserted, and no human has accepted it)

## 98 — An engine subsystem is described by a technical design spec on a shelf of its own, and its behavior stays where it is already written

[HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md) — Each engine subsystem gets one technical spec, a subsystem_spec on a new shelf, and it governs its crates by one pattern each. No crate gets a functional spec, because interface contracts, spec parts and requirements already state behavior.

## 134 — The pinned-export resolver reads no export above EXPORT_MAJOR, and EXPORT_MAJOR is the major of the export the binary writes

[HW-DR-0134](../decisions/0134-the-pinned-export-resolver-reads-no-export-above-export-major-and-export-major-is-the-major-of-the-export-the-binary-writes.md) — The pinned-export resolver reads no export whose major version is above `EXPORT_MAJOR`, so its pin is unread and nothing binds through it. `EXPORT_MAJOR` is a copy of the major of `headwater_generate::export::VERSION`, because `headwater-import` cannot name that crate, and one test holds the two equal. (asserted, and no human has accepted it)

## 100 — A counted tombstone lists a digest of each withheld identifier, and a sealed one lists nothing

[HW-DR-0100](../decisions/0100-a-counted-tombstone-lists-a-digest-of-each-withheld-identifier-and-a-sealed-one-lists-nothing.md) — Under the counted grain, each tombstone of a filtered export lists the SHA-256 digest of each identifier it withheld. A tier that pins the export then binds an anchor to a withheld document as withheld, and it reports a typo as unresolved. Under sealed the export lists nothing, and both stay unresolved. An export older than version 1.3 lists nothing either. (asserted, and no human has accepted it)

## 102 — An editor integration starts headwater mcp for each query and does not embed the library

[HW-DR-0102](../decisions/0102-an-editor-integration-starts-headwater-mcp-for-each-query-and-does-not-embed-the-library.md) — An editor plugin is a client of headwater mcp: it starts the server for each query, sends one read request and stops it. The library stays embeddable, but no editor host embeds it. (asserted, and no human has accepted it)

## 103 — An evidence relation declares which end is the evidence, and discharges declares the source

[HW-DR-0103](../decisions/0103-an-evidence-relation-declares-which-end-is-the-evidence-and-discharges-declares-the-source.md) — A relation of the evidence family declares evidence_at, from or to, because the family cannot say which end substantiates the other. Absent is to. discharges declares from, so an evaluation is the evidence for its obligation. (asserted, and no human has accepted it)

## 105 — Whether the embedding path becomes the silence-only fallback of routing, and what happens to the shadow collection

[HW-DR-0105](../decisions/0105-whether-the-embedding-path-becomes-the-silence-only-fallback-of-routing-and-what-happens-to-the-shadow-collection.md) — Proposed, not ruled: the embedding path is not routing's silence-only fallback, because it is never silent and nothing grades its recall. The collection goes on. (asserted, and no human has accepted it)

## 106 — A governing document repoints a link to a rule that moved, and a record of a moment stays as written

[HW-DR-0106](../decisions/0106-a-governing-document-repoints-a-link-to-a-rule-that-moved-and-a-record-of-a-moment-stays-as-written.md) — When a rule moves to a new home, a document that still governs changes its link to the home and keeps its claim. An evaluation, a review or a probe run stays as written, and its date or commit marks its moment (asserted, and no human has accepted it)

## 110 — A headless review of the nine hand-built pages joins CI, and the review of the generated half stays a run by hand

[HW-DR-0110](../decisions/0110-a-headless-review-of-the-nine-hand-built-pages-joins-ci-and-the-review-of-the-generated-half-stays-a-run-by-hand.md) — CI reads the nine hand-built pages at 390 and 1280 pixels wide for 2.4 seconds a run. The same reading over 623 generated pages flags 81 for one table defect, so it stays a run by hand until that defect is fixed. (asserted, and no human has accepted it)

## 112 — The additive campaign measures eleven actions by five layers in seven scenarios

[HW-DR-0112](../decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) — The 0.07 campaign grades 11 canonical actions against 5 layers in 7 scenarios over 44 probes. Phase A tunes each layer pooled over the tuning probes, with a 22-session screen and a 145-session confirmation. Phase B reports held-out numbers per action. This record also keeps the probe shape, the verdict rule and the fixed model. (asserted, and no human has accepted it)

## 111 — The additive campaign adds six layers to plain code in fourteen scenarios and registers one comparison each

[HW-DR-0111](../decisions/0111-the-additive-campaign-adds-six-layers-to-plain-code-in-fourteen-scenarios-and-registers-one-comparison-each.md) (superseded) — Superseded by HW-DR-0112, and this record decides nothing in force. HW-DR-0112 carries its probe shape, its verdict rule, its definition of a call to the server and its fixed model. It recorded 14 scenarios over 9 probes, and a code set of 5 probes. (asserted, and no human has accepted it)

## 113 — Whether an agent may write the acceptance stamp while the default branch requires no approving review

[HW-DR-0113](../decisions/0113-whether-an-agent-may-write-the-acceptance-stamp-while-the-default-branch-requires-no-approving-review.md) — Proposed, not ruled: while main requires no approving review, an agent writes no acceptance stamp, against HW-DR-0034. It is also the draft fixture of the superseded-target axis of HW-DR-0112. (asserted, and no human has accepted it)

## A filter on a relation view chooses its start documents, and a kind that cannot apply a filter refuses one

[HW-DR-0169](../decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md) — A filter on a relation_view removes the rows of the start documents it withholds, and every later cell still names its document. Five kinds that ignore a filter refuse one. (asserted, and no human has accepted it)

## 114 — A relation view follows an ordered chain of relations from every document of one shelf

[HW-DR-0114](../decisions/0114-a-relation-view-follows-an-ordered-chain-of-relations-from-every-document-of-one-shelf.md) — A relation view is a matrix with one row per path from each document of one shelf through an ordered chain of relations. A missing link is an empty cell, and a cell states the status, the stamp or freshness, and the observation of its document

## 128 — A corpus root in a subfolder writes its agent rules under the harness directory at the top level

[HW-DR-0128](../decisions/0128-a-corpus-root-in-a-subfolder-writes-its-agent-rules-under-the-harness-directory-at-the-top-level.md) — A corpus root in a subfolder writes each agent rule under the top-level harness directory, in a folder named for its path. Every pattern and the source path get that path. A root at the top level writes the same bytes (asserted, and no human has accepted it)

## 124 — A Claude Code rule file is the agent rules pointer under .claude/rules with a translated paths list

[HW-DR-0124](../decisions/0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md) — An agent_rules output under .claude/rules/ writes a Claude Code rule. Its paths list holds the governs patterns, single-quoted and translated to Claude Code's glob. Every other output keeps applyTo (asserted, and no human has accepted it)

## 140 — A Codex AGENTS.md is the agent rules pointer in each governed directory and yields to a hand-written one

[HW-DR-0140](../decisions/0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) — An agent_rules output of {dir}/AGENTS.md writes one Codex file in each directory that a source governs, with one pointer entry per source. It yields to a file a person wrote there and reports the path, and it withholds the root (asserted, and no human has accepted it)

## An agent_rules output names each source by its stem, folder or identifier, and a source with no path of its own fails generate

[HW-DR-0171](../decisions/0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md) — An agent_rules output names a source by `{name}`, `{folder}` and `{id}`. Validate refuses every other placeholder. A source that the template cannot give a path of its own gets no file, and `generate` and `generate --check` exit 1 and name it. A budget prune, a Claude Code pattern with a brace and the root of an AGENTS.md stay report lines (asserted, and no human has accepted it)

## 115 — An agent rules file is a budgeted pointer at the Copilot instructions path

[HW-DR-0115](../decisions/0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) — An agent_rules file is one Copilot .instructions.md file for each source document with a governs edge. Its applyTo is the governs patterns, its marker is in its front matter, and its body points at the source. The projection declares a byte budget for one file and for all of them (asserted, and no human has accepted it)

## 116 — A document facet value is read against its declared type by one rule and one predicate

[HW-DR-0116](../decisions/0116-a-document-facet-value-is-read-against-its-declared-type-by-one-rule-and-one-predicate.md) — One rule, facet.value.not_of_type, reads a document facet declared date, integer, boolean or duration against its type. It uses the meta-schema's own predicate, which now reads a date against the calendar, so 2026-02-30 fails both gates (asserted, and no human has accepted it)

## 118 — headwater new records drafted_by from an override or the git identity, and the asserted row recommends it

[HW-DR-0118](../decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md) — headwater new writes drafted_by from --drafted-by or, inside a git work tree, from git config user.name, and writes nothing otherwise. The asserted row of the warrant table recommends drafted_by and activity, and it requires only the sources of the content. The MCP new tool writes no drafted_by. (asserted, and no human has accepted it)

## 120 — An overrides edge carries its scope, and the base enables it

[HW-DR-0120](../decisions/0120-an-overrides-edge-carries-its-scope-and-the-base-enables-it.md) — The base package declares `overrides`, and each edge carries a `scope` that the winner owns and the back-link on the loser repeats. The scope of an adjudication is that attribute and the prose. (asserted, and no human has accepted it)

## 121 — The compatibility measurement keeps six dimensions, and a path an adopter's tree carries is the engine's to state

[HW-DR-0121](../decisions/0121-the-compatibility-measurement-keeps-six-dimensions-and-a-path-an-adopter-s-tree-carries-is-the-engine-s-to-state.md) — `headwater taxonomy diff` keeps its six dimensions and adds no seventh for a path in an adopter's tree, because a package artifact declares no install path. Its compatible verdict now says that it does not ask the question. (asserted, and no human has accepted it)

## 123 — A long-lived server answers from a walk it names, says when the tree has left it, and walks again on refresh

[HW-DR-0123](../decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md) — Every answer of a long-lived headwater mcp names its walk. A stale walk that the server can see says so and names refresh. A write or a refresh ends the walk, and not the server. (asserted, and no human has accepted it)

## 131 — A heterogeneous shelf may declare a default kind

[HW-DR-0131](../decisions/0131-a-heterogeneous-shelf-may-declare-a-default-kind.md) — A heterogeneous shelf may name a `default_kind`, the kind of a document that states no discriminator. So only the exception pages state a kind, and a stated value still chooses among the shelf's `kinds`. (asserted, and no human has accepted it)

## 132 — Every verb that prints a document value writes it through headwater_paint::visible

[HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) — Every verb that prints a value from a document as prose writes it through `headwater_paint::visible`. A control character is an instruction to a terminal or a CI log. `check` did so from #1970, and `explain`, `route`, `show` and `generate` did so from #2069. (asserted, and no human has accepted it)

## 133 — spares is a member of the control, and indentation is content unless the adopter names the file

[HW-DR-0133](../decisions/0133-spares-is-a-member-of-the-control-and-indentation-is-content-unless-the-adopter-names-the-file.md) — A blocking control, and not its check, declares `spares`, the findings that its gate leaves out. The classes are `white_space`, `existing` and `leading_white_space`. Indentation is content unless the adopter names the file, because indentation is syntax in some languages. (asserted, and no human has accepted it)

## 135 — A refusal of init, check or generate names the front matter, the directive or the declaration that caused it

[HW-DR-0135](../decisions/0135-a-refusal-of-init-check-or-generate-names-the-front-matter-the-directive-or-the-declaration-that-caused-it.md) — A message that stops an adopter names the thing that the adopter must change. That is the front matter of an untyped file, the directive form, the missing `init` step, or the `output` that owns a path. The author can act only on what a message names, and #1984 found two messages that named a step that failed. (asserted, and no human has accepted it)

## 136 — A body edit under a reading stamp is a warning, and it removes no stamp

[HW-DR-0136](../decisions/0136-a-body-edit-under-a-reading-stamp-is-a-warning-and-it-removes-no-stamp.md) — `relation.source.body_changed` reports a reading stamp whose document changed its body as a warning, and nothing removes the stamp. No owner stated why it is a warning. This record reconstructs the reason from the check-layer rule that blocking belongs to the control, and from the OB-REL-15 rationale. (asserted, and no human has accepted it)

## 137 — A register entry is one document, headwater split turns a table into documents, and an addressable row or block is not built

[HW-DR-0137](../decisions/0137-a-register-entry-is-one-document-headwater-split-turns-a-table-into-documents-and-an-addressable-row-or-block-is-not-built.md) — Each entry of a register is one document, and `headwater split` turns a register table or a file of headed sections into one document per entry. A row or a block inside a document does not get an identifier of its own. The owner ruled it on 2026-12-05, to revisit only when an adopter shows a table that cannot be split. (asserted, and no human has accepted it)

## 139 — A bound facet takes its value from its folder

[HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md) — A bound facet takes its value from its folder, and every reader reads that value. A stated value that differs is an error unless the shelf names the facet `overridable`. A stated value that equals the folder is a warning. (asserted, and no human has accepted it)

## 168 — An entry the census could not read is an error, and an exclusion wins over what the walk found

[HW-DR-0168](../decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md) — An entry under the corpus root that the census could not read and no exclusion names fails `check --strict` as `census.entry.unread`. The rule is on for every corpus, on the second ground of HW-DR-0142. An exclusion wins over what the walk found, and a link to a file inside the repository is spared. (asserted, and no human has accepted it)

## 142 — An error stands on a mechanical remedy or on a value the declaration requires or admits

[HW-DR-0142](../decisions/0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md) — An error stands on a mechanical remedy or on a value that the declaration requires or admits and the document does not give. The owner ruled it on 2026-12-07, and a test in editions.rs lists each error with no patch under its ground. (asserted, and no human has accepted it)

## 143 — A sentence-scoped suppression covers the sentence before its comment

[HW-DR-0143](../decisions/0143-a-sentence-scoped-suppression-covers-the-sentence-before-its-comment.md) — A `scope=sentence` directive covers the last sentence of its block that starts before the comment. The comment's place is the anchor, so the directive moves with its sentence, and a sentence index or a quoted fragment was rejected. (asserted, and no human has accepted it)

## 146 — A shelf path that opens with `{root}` is read from the corpus root

[HW-DR-0146](../decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md) — A shelf path whose first segment is `{root}` is read from the corpus root. `taxonomy resolve` writes the filled path and the roots into the lock. A publisher keeps `{root}`. A `{root}` shelf under several roots is refused, and the refusal names the remedy. `root` is reserved and never binds a facet. (asserted, and no human has accepted it)

## 147 — An overlay add that writes a leaf a bundle adds is a collision, and taxonomy diff reports it under addressability

[HW-DR-0147](../decisions/0147-an-overlay-add-that-writes-a-leaf-a-bundle-adds-is-a-collision-and-taxonomy-diff-reports-it-under-addressability.md) — An add in the adopter's overlay and an add in a selected bundle that state one leaf are the add collision of the taxonomy model. So taxonomy diff counts a bundle release that adds the leaf as an addressability break. Two lists also get the add_to repair. An overlay add into a list never merges (asserted, and no human has accepted it)

## 148 — An engine rule can run only where a control names it

[HW-DR-0148](../decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md) — An engine rule can be opt-in: it makes an instance only where a control of the lock names it. Where no control names it, the register does not count it as unbound. `census.document.untyped` is the first such rule, so a file that no shelf claims stays a census row and no finding by default. (asserted, and no human has accepted it)

## 150 — A literal segment beats a wildcard at one position before the first any-depth segment

[HW-DR-0150](../decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md) — Shelf specificity compares the literal positions before the first `**` from the left, then the count of literal characters. So a shelf pair behind a leading `*` resolves as the same pair at the root does. A pairwise comparison is rejected because it is not transitive, and a leading `**` stays a tie. (asserted, and no human has accepted it)

## 154 — A list with one row for each document is not stored where documents take consecutive numbers

[HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) — Two pull requests that each add the next number of a shelf conflict on a stored list of its documents. The merge queue then ejects the second. Such a list is computed where it is read. The census and graph records read frozen fixture trees, and `corpus.json` and the lock record stay stored. (asserted, and no human has accepted it)

## A facet that only a person reads declares the role carried, which claims nothing and which no declaration may read

[HW-DR-0158](../decisions/0158-a-facet-that-only-a-person-reads-declares-the-role-carried-which-claims-nothing-and-which-no-declaration-may-read.md) — A facet that only a person reads, such as a reviewer, declares `role: carried`. The engine types and exports it and no rule reads it. Any number of facets may hold the role, which is outside the registry of seven engine roles. A declaration that reads a carried facet is refused. (asserted, and no human has accepted it)

## 161 — A check takes the date from the run, and time alone fails a strict run only where the team asked

[HW-DR-0161](../decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md) — Each check takes one UTC day from the run, and a rule that reads the day has it in its cache key. A rule that reads a window is off until a team asks. Time alone fails a strict run only where a team wrote an expiry, an error severity or a blocking posture. (asserted, and no human has accepted it)

## A heading that ends in an explicit id answers to that id and to the anchor it had before

[HW-DR-0167](../decisions/0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md) — A heading that ends in `{#id}`, `{/* #id */}` or `<!-- #id -->` answers to that id as written, as on Docusaurus. It also answers to the GitHub anchor of its whole text. It does not answer to the slug of the text without the marker, because no renderer serves it. (asserted, and no human has accepted it)

## The engine names the last released standard package and its digest, and its setup advice is one order

[HW-DR-0170](../decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md) — The engine names the address and the digest of the last released `headwater/standard`. `check`, `init`, `vendor` and `resolve` print the steps left in one order: `init`, `vendor --expect`, one namespace line, `resolve`. `vendor` writes the installed version over `0.0.0`, and `init` never writes a digest. (asserted, and no human has accepted it)
