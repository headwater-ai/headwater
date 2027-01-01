---
id: HW-HOW-bring-an-existing-docs-tree-under-headwater
status: current
status_since: 2026-12-01
summary: "You type an existing page in place. A command proposes its front matter from what the page shows, and you add the rest by hand. The headwater new verb never overwrites a file."
last_verified: 2026-12-01
title: "Bring an existing docs tree under Headwater"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0012
    - HW-SPEC-distribution-and-federation
    - HW-IFACE-headwater-init
    - HW-IFACE-headwater-infer
    - HW-IFACE-headwater-generate
    - HW-DR-0167
    - HW-DR-0199
---

# Bring an existing docs tree under Headwater

**Audience:** an adopter of Headwater, in a repository of their own that already holds Markdown pages.

[The tutorial](../tutorials/your-first-governed-corpus.md) starts from an empty directory, and every document in it starts at `headwater new`. This guide starts from a tree that already has pages. Most of those pages have no front matter, so nothing types them yet. [HW-DR-0012](../decisions/0012-migration-path-for-an-existing-corpus.md) states the route: the engine reports what it cannot type, and you type each page where it stands. `headwater infer --headers` proposes the front matter of an existing page from what that page shows. Each step below names what you add by hand.

## Before you start

- The `headwater` binary on your path. [The tutorial](../tutorials/your-first-governed-corpus.md#before-you-start) says how to install it.
- A repository with a directory of Markdown pages, such as `docs/`.
- A taxonomy package that you can vendor. [Step 3 of the tutorial](../tutorials/your-first-governed-corpus.md#step-3--fetch-the-package-into-your-tree) vendors `headwater/standard`, and this guide uses the same package.

Two facts decide most of the work.

- **`headwater new` writes a new file and never overwrites one.** It is the right verb for a page that you have not written yet. It is the wrong verb for a page that exists, because the page that it writes sits beside yours and yours stays untyped.
- **A page is typed when a shelf claims its path and its front matter gives the facets that its kind requires.** A shelf is a path pattern in the taxonomy. The engine reads the kind from the shelf, and the page supplies the rest.

## Steps

### The core path

Do these steps in this order. Each tree needs them, but skip the `id` step if no page of yours has that key.

#### See what is broken first

Run `headwater survey` at the top of the repository. It needs no setup and writes nothing. It reads each Markdown file that git tracks, and it reports each link to a file or a heading that is not there. It also reports each replacement of one file by another that only one of the two files records. It leaves out the findings in templates and test files, and `--all` shows them. [The contract](../interfaces/headwater-survey.md) gives the links that it does not judge.

#### Start the corpus in the right order

Do these five things, in this order:

1. Run `headwater init`.
2. Run the `headwater taxonomy vendor` command that `init` prints. It names the address and the digest of the package.
3. Add the line `  namespace: ACME` below `corpus:` in `.headwater/taxonomy.yml`. Replace ACME with the prefix of your own document numbers, as in ACME-DR-0001.
4. Run `headwater taxonomy resolve`.
5. Run `headwater infer`.

`headwater init` writes `.headwater/taxonomy.yml` and `.headwater/overlay.yml`. It also writes `.headwater/.gitignore`, which [keeps the files you do not commit](../interfaces/headwater-init.md#the-files-that-git-ignores) out of `git status`. It proposes a directory named `docs`, `doc` or `documentation` as the corpus root, and otherwise the directory with the most Markdown files. It prints the other directories that it found, with their counts. Then it prints the steps that are left, with their numbers.

`headwater taxonomy vendor` installs the package and writes its digest into `.headwater/taxonomy.yml`. Look at the `version` line under `taxonomy:` in that file. If it still says `0.0.0`, write there the version that `vendor` printed. With no network, get the zip another way, unpack it outside the repository, and give `vendor` the directory in place of the address. `headwater taxonomy resolve` then writes `.headwater/taxonomy.lock`, and every other verb reads that lock.

On a tree with no `.headwater/` directory, each verb that reads the lock refuses and prints the same steps with their numbers ([HW-DR-0170](../decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md)).

#### Declare a shelf and a kind from the fragment

`headwater infer` prints a section, `what this taxonomy does not explain`. It proposes an overlay fragment: one shelf, one kind and one purpose for each directory that holds two or more pages with front matter. Each line of the fragment goes under the `add:` key of `.headwater/overlay.yml` without an edit. An overlay can also be a block of `.headwater/taxonomy.yml` ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). The section then names that block, and it indents the fragment to fit there.

Read the fragment before you paste it. The purpose is a first draft, because a tree does not say what a page is for. The kind requires each front-matter key that every page of the directory writes, so remove a requirement that you do not mean. It also requires each heading that every page writes. A heading that ends in an explicit id, such as `## Setup {#install}` on a Docusaurus site, gives the section `Setup`. A link to `#install` also resolves ([HW-DR-0167](../decisions/0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md)).

Then do these two things in order:

1. Put the fragment under `add:` in `.headwater/overlay.yml`.
2. Run `headwater taxonomy resolve`.

**A directory of pages with no front matter gets no fragment.** The fragment reads front matter as its evidence, and such a directory has none. `infer` names each of its pages with the reason `no front matter`. Declare a purpose, a kind and a shelf for it yourself, in the shape that the fragment writes. Keep the shelf homogeneous, so that the path alone names the kind. These lines declare a `guides` shelf for `docs/guides/`:

```yaml
add:
  purposes.guides:
    intent: "tell a reader how to do one task"
    answers: ["guides"]
  kinds.guides:
    is_a: governed_document
    purpose: guides
    lifecycle: standard
    facets:
      require: [title]
  shelves.guides:
    title: "Guides"
    path: "docs/guides/*.md"
    homogeneous: true
    kind: guides
```

In `headwater/standard` as it ships, `governed_document` has no lifecycle. There, `lifecycle: standard` lets `headwater check --fix` mark a replaced `current` page `superseded`, and without that line the status stays. In the second case, `headwater check` does not report the old status. For that package, the fragment writes the same line for each kind that it proposes. If your overlay gives `governed_document` a lifecycle, your kind inherits it, and you can remove the line.

Run `headwater taxonomy resolve` again. A kind that `is_a: governed_document` also requires the facets that `governed_document` requires, so the next step names more facets than this block does.

**A folder that is outside the corpus root is not read as part of the corpus, also when a shelf names it.** If you declare a shelf at `wiki/*.md` and the root is `docs`, `headwater check` gives the warning `taxonomy.shelf.unread`. To have those pages read, add the folder to the corpus roots in `.headwater/taxonomy.yml`:

```yaml
corpus:
  roots:
    - docs
    - wiki
```

The `roots:` list replaces the `root:` line, because the engine refuses the two together. [Govern a monorepo as one corpus](govern-a-monorepo-as-one-corpus.md) shows a repository with several roots.

#### Add front matter to each existing page

`headwater check` names each page that a shelf claims and that has no front matter. The line names each facet that you must write, and it leaves out a required facet whose value the folder or the corpus root gives:

```text
  docs/guides/install.md
    untyped: no front matter, so nobody has typed this file. It sits on the
      `guides` shelf, which types every file `guides`. Type it in place: open it
      with a `---` block that gives `status`, `status_since`, `summary`,
      `last_verified` and `title`. `headwater new guides` writes a new file and
      never overwrites this one
```

`headwater explain <path>` prints the same line for one page.

Many pages already show some of those facets, such as a title, a status line, a date or a number in the file name. Let the command read them:

1. Exclude each file that is not a document, as [Exclude what is not a document](#exclude-what-is-not-a-document) shows. The command reads each page that the shelf claims, and that includes a template and a `README.md`.
2. Run `headwater infer --headers docs/guides`. It prints a header for each page that has none, and names what that page does not show. It also names each page that gets no header, with the reason. It writes nothing.
3. Run the same command with `--write`. It puts each header at the top of its page and changes no other byte.
4. Run `headwater check --fix`, which writes the claim file of each new `id`.
5. Read each header against its page. Correct a wrong value, remove each `# proposed` comment, and add the facets that the report named.
6. Write `warrant: accepted` and `accepted_by` in the `provenance` block of each page that you read.

The command never writes `last_verified` or `accepted_by`, because a file does not show who read it or when ([HW-DR-0199](../decisions/0199-a-command-proposes-the-header-of-each-existing-file-from-that-file-alone-and-a-person-accepts-each-one.md)). After step 3, `headwater check --strict` fails until each required facet is in the page or is [recorded as adoption debt](#record-the-rest-as-adoption-debt). [The contract](../interfaces/headwater-infer.md#a-header-for-each-existing-file) gives the source of each value.

To type a page by hand, write the block at its top, before the first heading:

```markdown
---
title: "Install"
status: draft
status_since: 2026-01-15
summary: "How to install the service on one host."
last_verified: 2026-01-15
---

# Install
```

Give each facet that the line names. A facet with a closed set of values, such as `status`, takes a value from its set, and `headwater check` reports a value outside it. Once a page is typed, `headwater explain <path>` prints its kind, its required facets and its required sections. A page that writes no `id` is an `identifier.unusable` error, because no edge can name it. Where the kind declares an identifier scheme, the finding is on the page. Where the kind declares none, one finding on `.headwater/taxonomy.lock` names the kind and counts its pages. Write an `id`, or record the finding as adoption debt below. Run `headwater check` again after each page or each directory.

A kind can declare an identifier scheme, as `decision` in `headwater/standard` does. Where the scheme sets `allocation: reconcile-first`, or the shelf declares a `layout`, each identifier needs a claim file. With claim files, two branches that give one identifier to two pages get a merge conflict. A page of a kind with no scheme, such as `guides` above, needs no claim.

A page that you typed by hand, or with `infer --headers`, has no claim file. So the first check after you write the `id` values reports one `identifier.claim.missing` error for each page that needs one. Run `headwater check --fix`, which writes the claim files, one for each identifier, under `.headwater/ids/`. The command also makes the other corrections that need no judgment, so read the diff. Then commit the claim files with the pages.

An `id` that two pages share gets no claim and no `identifier.claim.missing` error. Each of the two pages keeps an `identifier.claimed_twice` error. Correct the `id` of one page, and run `headwater check --fix` again.

A shelf that admits more than one kind names a discriminator facet instead. The line then names that facet and the kinds that the shelf admits. Write the facet with the kind that the page is, and then the facets of that kind.

A directory can hold one main kind and a few other pages, such as one index page in a directory of design notes. Declare the shelf heterogeneous, and give it a `default_kind` that names the main kind. Write the discriminator facet on the other pages only. A page that writes no discriminator takes the main kind and all of its required sections. Do not make the discriminator facet required, because then each page of the main kind must write it again.

#### If your pages already have an `id` key

A tool that builds a site can write an `id` key into the front matter of a page. So your pages can have that key before you start. The fragment of `headwater infer` declares no identifier scheme. Only an `id` value in the front matter of a page names it, and the engine does not allocate that value.

- **Some pages of a proposed kind have no `id`.** The kind gets the one `identifier.unusable` finding on `.headwater/taxonomy.lock` that the step above describes ([HW-DR-0183](../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md)).
- **The `id` of a page is a list.** That page gets its own finding.
- **Another tool wrote the `id`, such as `index`.** The value can stay. No scheme covers it, so the engine does not compare it with the `id` of another page ([HW-DR-0166](../decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)).

A second `#` comment in the fragment gives the count of the pages of the first two cases.

#### Exclude what is not a document

Some Markdown files are not documents of your corpus. Examples are a changelog that a release tool writes and a copy of the pages of another project. Exclude each one in `.headwater/taxonomy.yml`, with the reason:

```yaml
corpus:
  root: docs
  exclude:
    - path: docs/vendor/**
      reason: >-
        a copy of another project's pages, which that project governs
```

Also exclude each entry that is not a document and that the engine cannot read. Examples are a symbolic link that leads out of the repository, a named pipe and a file of another format with a `---` header. Without an exclusion, `census.entry.unread` reports each such entry as an error, and `headwater check --strict` fails ([HW-DR-0168](../decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)). A symbolic link to a file inside the repository needs no exclusion.

The census still counts each excluded file, and it prints each pattern once with its reason and its count. `headwater check --verbose` also prints a row for each excluded file, with its pattern. An exclusion changes what a row says, and never whether there is a row.

#### Decide what the style checks do to old text

From version 6.0.0, the standard package reads the style of your prose. An existing tree meets these checks on its first run. A contraction, a British spelling and 14 wordy phrases are errors. A long sentence and a semicolon are warnings. On a tree of 45 decision records that another team wrote, the checks gave 66 errors and 115 warnings.

If you write British or Australian English, do [Write British or Australian English](#write-british-or-australian-english) before anything else. Then run `headwater check --fix`. It writes each correction that needs no judgment, one for each sentence in a run, so run it again until it writes nothing. Then use one of these two:

- Keep the checks. [The next step](#record-the-rest-as-adoption-debt) records the errors that remain as debt, so a strict run fails on new text alone.
- Turn the checks off. Put this line at the top level of `.headwater/overlay.yml`, and then run `headwater taxonomy resolve`:

```yaml
remove: [kinds.governed_document.language]
```

[The taxonomy model](../spec/taxonomy-model.md#language-is-declared-not-assumed) shows how to turn off one check or one kind.

#### Write British or Australian English

The standard package declares American spelling, so 24 British words such as `behaviour` and `organisation` are errors. To write British or Australian English, put these lines at the top level of `.headwater/overlay.yml`:

```yaml
override:
  regimes.language.default.tag: en-GB
```

For Australian English, write `en-AU` in place of `en-GB`. Then run `headwater taxonomy resolve`. Do this before you run `headwater check --fix`, because under the American tag the fix changes each of those words.

If your organization publishes its own package, put the same lines in the overlay of that package. Each repository that takes the package then writes nothing.

Each tag other than `en-US` turns off the built-in American list, and the two tags do the same thing. The engine then reports no spelling except the pairs that you declare. It does not check that a word is British or Australian, and it does not refuse an American word. To refuse one, declare it with the form that you write:

```yaml
add:
  regimes.language.default.spellings: {behavior: behaviour}
```

A heading that the kind of the document requires is never reported for its spelling. [The taxonomy model](../spec/taxonomy-model.md#a-tag-such-as-en-gb-or-en-au-states-british-or-australian-spelling) states the rule in full.

#### Record the rest as adoption debt

A tree that has run for years has more findings than one change can fix. Run `headwater check --fix` before you record them. `infer --write` records a missing claim as debt, in an adoption task. While that task is open, `--fix` writes no claim for the page. The `until` date of the task is the last day that it is open. After that date, `--fix` writes the claim. If `headwater check` reports links that work on your site, do [Declare how your site reads links](#declare-how-your-site-reads-links) first. If you do not, the run records those links as debt.

`headwater infer --write --owner <name>` records each finding that would fail `headwater check --strict` and that no task accounts for, in the `adoption` block of `.headwater/taxonomy.lock`. Those findings are the errors, and each finding that a blocking control discharges. The run reads the resolved taxonomy. So it also records each such finding that your overlay fragment causes. A finding that the block holds does not fail `headwater check --strict`. A second run with the same inputs records no new task.

`infer` does not record an advisory finding. Such a finding does not fail a strict run. The next `headwater check` still reports it as a live finding, and the total of findings counts it. `infer` prints the count of the advisory findings that it left live. Under the total, the report gives the held findings by severity, for example `12 held as debt: 12 errors, 0 warnings`. `headwater check --verbose` lists each held finding under `not reported`. Read the tasks that a run wrote before you commit them, and fix the ones that are cheap now. When you move a document that the block holds, run `headwater infer --move <old path> <new path>` after `git mv`. The pair then follows the document and keeps its owner and its end date. A second `infer --write` gives it a new task with a new end date.

A green `headwater check --strict` with the summaries held as debt does not mean that `headwater route` gives good pointers. A route reads the `summary` of a document to rank it. A document with no summary gives the route only its path and its facet values. So write the `summary` of each page, and declare its `governs` edges. Do both before you rely on `route` and on the hook that runs it for an AI agent. When more than half of the documents that a route ranked carry no summary, the route report says so, with the count ([headwater route](../interfaces/headwater-route.md)).

### When you meet one of these cases

Only some trees need a topic below. Read a topic when your tree has the case that its heading names. Read the topics in the order that you meet the cases, but read the first split topic before the second.

#### Split a register table into one document per row

A register is one page that keeps many entries, such as a table with one requirement in each row. The checks read a document, so a row inside a register is invisible to them. Run [`headwater split`](../interfaces/headwater-split.md) without `--write` first, and read the plan:

```sh
headwater split docs/register.md --kind requirement --id ID --title Title \
  --field Summary=summary --section Requirement --section Verification
```

Map every column to the identifier, the title, a facet or a section. The command refuses a column that has no mapping. It also refuses a row that has more or fewer cells than the header, and a row with no identifier. It names each refusal as `docs/register.md:<line>`. Repair each named line, or give `--mint` to mint an identifier for a row that has none. When the plan has no refusal, run the same command with `--write`. It creates every document and its claim, or none. An identifier that the scheme does not admit stays as a former identifier, so `headwater explain <old id>` finds the new document. The command rewrites each relative link in a row, so that the link reaches the same file from the new document. The plan names each link that it leaves for you to repair, such as a link to a heading of the register. The command does not change the register. Replace each row with a link to its new document, or remove the register, in the same change.

#### Split headed sections into one document per heading

A file can keep one entry under each heading, such as one decision under each `##` heading. Give the heading level in place of the columns:

```sh
headwater split docs/decisions.md --kind decision --heading 2 --heading-id
```

With `--heading-id`, the first word of each heading is the identifier, and the remaining words are the title. The body of each document is the text of its section without the heading line. Only links in it change, as they do for a table. A relative link gets a new path, and a reference link can become an inline link. The command refuses a heading with no title, and text under a higher heading that has no heading at the level. A refused run writes nothing, so repair the named lines and run the command again. Read the plan, then run the same command with `--write`. A run after the write finds every entry already split and writes nothing.

#### Declare how your site reads links

A site builder can read a link in a different way from GitHub. VitePress is one example. It reads a link that opens with `/` from its source directory, and it adds the page extension itself. Its heading anchors also differ, so `## build.lib` answers to `#build-lib`. Without a declaration, `headwater check` reports each such link, although it works on the site. Do not rewrite the links. Declare the site in `.headwater/taxonomy.yml` instead ([HW-DR-0179](../decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)):

```yaml
engine: ">=0.16.0"
corpus:
  root: docs
  sites:
    - root: docs
      page_extension: .md
      anchors: vitepress
```

`root` is the directory that a link with a leading `/` starts from. `page_extension` is the extension of a source page. Write it when your links leave it out or write `.html`. `anchors` is `github` or `vitepress`. Leave it out to read the GitHub anchor and each explicit id. An engine before 0.16.0 ignores the `sites` key, so raise the `engine` key as the example does.

Then run `headwater check` again. A link that the site serves passes, and a link that is broken on the site is still reported. [The contract of `headwater check`](../interfaces/headwater-check.md) lists what the key refuses. No key reads VitePress `rewrites`, `base` or a `public/` directory. If a script copies pages into the site before the build, run that step before `headwater check`.

#### Mark a deliberate exception in the page

Where a rule is wrong for one block, or right and the text stands anyway, write a directive in the page:

```markdown
The term the cited authors use. <!-- headwater allow=language.retired_term.used scope=block until=2027-12-31 reason=false_positive note=quoting the source -->
```

`until` is required, so no exception is permanent. `reason` takes one of two values: `false_positive` where the rule is wrong, and `accepted_deviation` where the rule is right and the text stands anyway. `scope` is `block`, `file` or `sentence`. A `sentence` directive covers the sentence just before the comment, so write the comment after that sentence, and the rest of the paragraph stays checked. `headwater help check` shows the same form. When no directive applied, the `suppressions` block names the help command:

```text
suppressions
  0 findings hidden by 0 of 0 directives read
  `headwater help check` shows the directive that hides a finding
```

#### See which code no document governs

A document that states the code it describes declares a `governs` edge to that code. To learn which code no document reaches, declare the part of the tree that you expect a document to govern, under `add:` in the overlay:

```yaml
add:
  anchors.code_path.scope:
    - src/**
    - scripts/**
```

`headwater taxonomy validate` refuses a pattern that matches no entry. `headwater taxonomy audit` prints the share of the in-scope entries that a `governs` edge reaches, for each pattern and in total.

#### Declare a facet that only a person reads

You can declare a facet that no rule reads, such as an `owner` that a person reads to know who to ask. `headwater taxonomy resolve` then refuses it, with a line that starts `relevance: nothing reads it`. You have two ways to stop the refusal, and the choice is whether `headwater check` must report a page that omits the value.

If nothing must be enforced, declare the role `carried` on the facet. The engine types the value and exports it, and no rule reads it:

```yaml
add:
  facets.reviewer:
    type: string
    required: false
    volatility: stable
    role: carried
```

If `headwater check` must report a page that omits the value, list the facet under `facets.require` of a kind, and do not declare the role. A carried facet that a kind requires is refused, because the role says that no rule reads it.

Do not list the facet under `facets.optional` of a kind only to stop the refusal. `optional` states which kind expects the facet, and no rule acts on it.

Give a carried facet whose value is a list no `type`, because a list under `type: string` is an error. `headwater new --facet` sets only a facet that the kind requires, so you type a carried value into the front matter yourself.

#### Move an authored file off a generated path

A projection writes a file at the path that its declaration gives in `output`. A shelf index, for example, can write `{shelf}/README.md` on each shelf. If your tree already has an authored `README.md` on that shelf, `headwater generate` does not overwrite it and refuses the run. The line names the declaration that owns the path:

```text
  shelf_index docs/decisions/README.md
    a file is there and it carries no generated-file marker, so this engine will not overwrite it. The `shelf_index` declaration with output `{shelf}/README.md` owns this path: change that `output`, or move the authored file
```

There are two ways out. Change the `output` of that declaration in the overlay, so that the projection writes somewhere else. Or move the authored file, and let the projection write the path.

## How to know it worked

- `headwater check` prints no untyped row for a page that you meant to type. Each remaining untyped row is a page that you chose to leave, and `headwater infer` names it under `what this taxonomy does not explain`.
- `headwater check --strict` exits 0. Each finding that remains is a pending adoption task or a directive with a date.
- `headwater generate` writes each projection, and you commit the files that it writes. `headwater generate --check` then exits 0, so no projection is blocked by an authored file.
- If you declared a scope in *See which code no document governs*, `headwater taxonomy audit` prints a share for `anchors.code_path.scope`. You then know which part of the tree no document governs.
