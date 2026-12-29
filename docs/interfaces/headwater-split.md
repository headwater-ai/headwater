---
id: HW-IFACE-headwater-split
status: current
status_since: 2026-12-06
summary: "How a register table or a file of headed sections becomes one document per entry, with each identifier kept, and why a bad row stops the whole split."
last_verified: 2026-12-16
title: "headwater split"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/split.rs
    - engine/crates/scaffold/src/split.rs
---

# headwater split

## Synopsis

    headwater split <file> --kind <kind> --title <column> [--id <column>]
                    [--field <column=facet>]... [--section <column>]...
                    [--directory <path>] [--mint] [--write] [--drafted-by <name>] [--now <date>]
                    [--root <path>]
    headwater split <file> --kind <kind> --heading <level> [--heading-id]
                    [--directory <path>] [--mint] [--write] [--drafted-by <name>] [--now <date>]
                    [--root <path>]

The command reads one register and plans one document for each entry in it. The first form reads a pipe table, with one entry in each row. The second form reads headed sections, with one entry under each heading at one level.

## Description

Each document has the kind that `--kind` names. The command places each document where [`headwater new`](headwater-new.md) places a document of that kind and title. It also writes the facets that `headwater new` writes and a prompt under each section that the document owes and the entry does not fill. A section that the kind owes under `sections.require_when` is owed only where its condition holds. The condition reads the values of the entry, the facets that `headwater new` writes, the folders of the path and the corpus root. A section that the entry fills is written whatever the condition says ([HW-DR-0182](../decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md)). Where the shelf leaves the directory open, `--directory` names it, as for `headwater new`. Every document of the run goes into that one directory.

**A table.** `--title` names the column that holds the title of each entry. `--id` names the identifier column. `--field` writes the cell of a column as the value of a front matter facet. `--section` writes the cell of a column as body text under a heading with the name of the column. Every column must have a mapping. The command refuses a column that has no mapping, so that no cell is lost.

**Headed sections.** `--heading 2` makes one document for each `##` heading. The body of the document is the text of the section without its heading line. It is byte for byte the text of the register, apart from the links that the command writes again. After the body, the command adds a prompt for each section that the document owes and the text does not hold. With `--heading-id`, the first word of each heading is the identifier, and the remaining words are the title. A heading inside a fenced code block is not a heading. Text before the first heading of the level is not an entry.

**Links.** A relative link in the register starts at the directory of the register, and the new document can be in a different directory. So the command rewrites each relative link, and the link then reaches the same target from the new document. The text, the title, the query and the fragment of the link stay. This applies to a cell of `--title`, `--section` or `--field`, and to a headed section and its heading. It applies to an inline link, an image, a reference link and the `href` of an `<a>` tag. A reference link whose definition stands outside the entry becomes an inline link, because the definition does not go into the document. This applies to every destination, such as an external URL. The file name of the document comes from the title as the register writes it, so a rewritten link does not change it.

These destinations stay as the register writes them:

- An absolute path, an external URL and an address in angle brackets.
- A link to a heading alone, such as `#limits`. If the new document has no such heading, the plan names the link.
- A relative link that the command cannot rewrite. The plan names each one. Examples are a path that climbs above the root and a link in the `--id` cell. Another is an `href` that holds a character reference, such as `&amp;`. If the register is outside the root, the command rewrites no relative link and names each one.

The plan names a link below the line of its entry, as `docs/register.md:<line>` with the link and the reason. Such a line does not refuse the split, and it does not change the exit status. The command does not read other HTML attributes, such as the `src` of an `<img>` tag.

**Identifiers.** The command keeps an identifier that the scheme of the kind admits. When the scheme does not admit an identifier, the document gets a new identifier, and the old one goes into the facet in the `former_identifier` role. [`headwater explain`](headwater-explain.md) then finds the document by its old identifier. An entry with no identifier is refused, unless you give `--mint`. All new identifiers come from one reconcile, in sequence. In a git work tree, that reconcile also reads the claim stores of every local branch and remote-tracking ref, as [`headwater new`](headwater-new.md) does. The command writes one claim file under `.headwater/ids/` for each identifier where the shelf takes claims (HW-DR-0054).

**Refusal.** The command refuses each part that it cannot split, by file and line. These parts are a row whose cell count is not the count of the header, an entry with no identifier where one is necessary, a heading with no title, and text under a higher heading that has no heading at the level. It also refuses an identifier that two entries carry and a target file that holds different bytes. A facet holds one value, so the command refuses two `--field` options that name one facet. That refusal names the facet and both options, and it has no line. It shows all the refusals in one run, and then it writes nothing. A refusal names the line, so that an adopter can quote it on [#2027](https://github.com/headwater-ai/headwater/issues/2027), which records whether an entry inside a register must be addressable.

**Write.** Without `--write`, the command prints the plan and writes nothing. With `--write`, it creates every claim and every document, or none. It creates the files one at a time and closes each one before the next. A run of 1,900 files therefore uses one file descriptor at a time. When a create, a write or a read back fails, the command removes every file that it created in the run.

**A second run.** An entry is already split when its identifier, kept or former, already names a document of the kind. An entry with a minted identifier is already split when a document of the kind has a file name that ends in the slug of its title. With `--directory`, only a document in that directory counts, so a split of one register into a second directory is not a second run. A target that holds the same bytes is already written. A second run over a register that the command split before writes nothing and exits 0.

The command never changes the register. After the split, replace each entry in the register with a link to its new document, or remove the register, in the same change.

## Preconditions

The corpus must load. The register must be a readable text file. For a table, the register must hold exactly one pipe table. A second table is refused, because the rows of one of the two tables would stay out of the split. The kind must be a kind of the lock with exactly one shelf. The command refuses a shelf whose path binds a facet to a folder, because it names no folder for an entry. Write such a document with [`headwater new`](headwater-new.md) and `--facet`. On a shelf that fixes the file name after a glob, such as `docs/modules/*/README.md`, every entry gets the one path `<directory>/README.md`. So the command refuses each entry after the first, by line, as a second entry on one path.

## Options

| Option | What it does |
|---|---|
| `<file>` | The register to read. A relative path starts at the root. |
| `--kind <kind>` | The kind of every new document. |
| `--title <column>` | The column that holds the title of each row. A table requires it. |
| `--id <column>` | The column that holds the identifier of each row. |
| `--field <column=facet>` | Writes the cell of the column as the value of the facet. Give it once for each column. A facet that the taxonomy does not declare is refused, and so is `id`, the facet in the `name` role and the facet in the `former_identifier` role. A facet that takes its value from the corpus root is refused, because `--directory` picks the root. A facet that a second `--field` names is refused too. |
| `--section <column>` | Writes the cell of the column as body text under a heading with the name of the column. A required section with the same name gets the cell in place of the prompt, also where its condition does not hold. |
| `--heading <level>` | Splits headed sections at this level, 1 to 6, in place of a table. It refuses the four table options. |
| `--heading-id` | With `--heading`, reads the first word of each heading as its identifier. |
| `--directory <path>` | The directory that every document of the run goes into, relative to the root. The shelf must leave the directory open, and the path must match the shelf, as for [`headwater new`](headwater-new.md). A shelf with a glob before its last segment, such as `docs/specifications/*/*.md`, requires it. A shelf whose last segment is a glob, such as `docs/standards/**`, accepts it when it is the folder of the shelf or a directory under it. A shelf that is one file refuses it. In a corpus of several roots, a shelf whose path opens with `{root}` requires it, and the directory picks the root. |
| `--mint` | Mints an identifier for an entry that has none. |
| `--write` | Creates the documents and their claims, all of them or none. |
| `--drafted-by <name>` | Writes `drafted_by` under `provenance` in each document. |
| `--now <date>` | The date that each document gets, as `YYYY-MM-DD`. The default is the date today in UTC. |
| `--root <path>` | Selects the repository to load. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that the plan was printed, or that every planned file was written, or that every entry was already split.

**1** means that the corpus did not load, the register could not be read, the options named no shape, or one or more parts of the register were refused. A refusal writes nothing. **1** also means that a write stopped. The command then removed every file it created, and standard error says whether any file stays.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads no environment variable.

## Files

| Path | How this verb treats it |
|---|---|
| The register | Read, and never written. |
| `.headwater/taxonomy.lock` | Read for the kind, its shelf, its facets, its required sections and its identifier scheme. |
| `.headwater/ids/` | Read for the identifiers that other branches claimed. With `--write`, one new claim file for each identifier, where the shelf takes claims. A claim file that exists is never overwritten. |
| the claim-store paths of every local branch and every remote-tracking ref | Read, with no network, to raise the bound of the reconcile. Outside a git work tree, or where git cannot read the refs, not read. |
| The documents of the corpus | Read, to find identifiers that are already spent and entries that are already split. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| The new documents | Created only with `--write`, after the whole plan has no refusal. A file that exists is never overwritten. |

## See also

[`headwater new`](headwater-new.md) scaffolds one document of a kind. [`headwater explain`](headwater-explain.md) finds a document by a former identifier. [Bring an existing docs tree under Headwater](../how-to/bring-an-existing-docs-tree-under-headwater.md) shows when to split a register.
