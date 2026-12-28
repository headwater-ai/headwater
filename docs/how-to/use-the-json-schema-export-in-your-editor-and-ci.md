---
id: HW-HOW-use-the-json-schema-export-in-your-editor-and-ci
status: current
status_since: 2026-12-26
summary: "One script cuts the JSON Schema export into a schema for each kind. Python, remark and Neovim then check front matter with those schemas, in CI or while you type."
last_verified: 2026-12-26
title: "Use the JSON Schema export in your editor and CI"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0013
    - HW-IFACE-headwater-export
---

# Use the JSON Schema export in your editor and CI

**Audience:** an adopter of Headwater, in a repository of their own. The consumer surface in `.headwater/overlay.yml` lists this guide, and `headwater check` holds it to that list.

`headwater export --format jsonschema` writes the front matter rules of your corpus as a JSON Schema. This guide cuts that export into one schema for each kind of document. Then it gives the schemas to three tools: a Python script, `remark` on the command line, and the Neovim editor. No tool of the three is part of Headwater.

## Before you start

This guide is optional. `headwater check` already reads each rule that the export holds, and it stays the full check. Use the export for a tool that must read front matter and cannot run `headwater`. Your editor can be such a tool, and so can a build that you already have. [HW-DR-0013](../decisions/0013-linkml-and-shacl-as-substrate.md) names your editor as the reader of this export.

You need these things:

- A corpus that `headwater check` already reads. [The tutorial](../tutorials/your-first-governed-corpus.md) makes one.
- `python3`, for the script that cuts the export. It uses the standard library alone. Headwater itself does not need `python3`.
- For the Python example, the `venv` module of `python3`. On Ubuntu, the package `python3-venv` supplies it.
- For the `remark` example, Node.js with `npm`.
- For the editor example, the `remark` example and Neovim 0.11 or later.

Take the examples that you need. Each one stands on step 1.

Each example ran on 2026-12-26 on Linux x86_64, against engine 0.19.0 and `headwater/standard` 5.13.1. The corpus was new, with an empty overlay and the namespace `ACME`. On 2026-12-27, step 1 gave the same schemas, byte for byte, with engine 0.20.0 and `headwater/standard` 6.0.0. No example ran on macOS or on Windows. The surface of Headwater does not list `npm`, `npx`, `node` or `nvim` as programs of an adopter. The shell blocks below run them on purpose, and each block says so in its source.

## Steps

### 1. Cut the export into one schema for each kind

The export is one file. Its `$defs` member holds a schema for each kind. Its `headwater:bindings` member says which files take which schema:

```json
"headwater:bindings": [
  { "path": "docs/decisions/**", "schema": "#/$defs/decision" },
  { "path": "docs/specifications/**", "schema": "#/$defs/specification" }
]
```

Each `path` is a glob from the root of your repository. Each `schema` is a pointer into the same file, in one of three forms:

- `#/$defs/<kind>` is a shelf that holds one kind.
- `#/$defs/<kind>@<shelf>` is a shelf that takes a facet from its folder names or from the corpus root. `#/$defs/@<shelf>` is such a shelf with more than one kind.
- `#` is a shelf that holds more than one kind. It points at the root of the export. The `allOf` member there selects a schema by the discriminator that the front matter states, for example `kind`.

No tool of this guide reads `headwater:bindings`, so a script turns it into files. Make `split_schema.py` at the root of your repository:

```python
# split_schema.py
import json, pathlib, sys


def specificity(binding):
    """How much of a path a glob fixes, as `headwater check` orders two shelves."""
    parts = binding["path"].split("/")
    fixed = parts[: parts.index("**")] if "**" in parts else parts
    literal = [not set(part) & set("*?") for part in fixed]
    while literal and not literal[-1]:
        literal.pop()
    return literal, sum(
        sum(c not in "*?" for c in part) if set(part) & set("*?") else len(part.encode())
        for part in parts
    )


export = json.load(sys.stdin)
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
index = out / "bindings.json"
if index.exists():
    # Remove the schemas that the last run wrote, and no other file.
    for old in json.loads(index.read_text()):
        (out / pathlib.Path(old["schema"]).name).unlink(missing_ok=True)
bindings = []
for binding in sorted(export["headwater:bindings"], key=specificity):
    pointer = binding["schema"]
    schema = {"$defs": export["$defs"]}
    if pointer == "#":
        # A shelf that holds more than one kind: the root selects one by `allOf`.
        name = "root"
        schema.update({"type": "object", "allOf": export["allOf"]})
    else:
        name = pointer.rsplit("/", 1)[1]
        schema["$ref"] = pointer
    (out / f"{name}.json").write_text(json.dumps(schema, indent=2) + "\n")
    bindings.append({"path": binding["path"], "schema": f"{out.as_posix()}/{name}.json"})
index.write_text(json.dumps(bindings, indent=2) + "\n")
```

Run it from the root of your repository:

```sh
headwater export --format jsonschema > export.json
python3 split_schema.py schemas < export.json
rm export.json
```

`schemas/` now has three files: `decision.json`, `specification.json` and `bindings.json`. To validate one kind, use the file that has its name. `bindings.json` gives each glob its schema, and each example below reads it:

```json
[
  {
    "path": "docs/decisions/**",
    "schema": "schemas/decision.json"
  },
  {
    "path": "docs/specifications/**",
    "schema": "schemas/specification.json"
  }
]
```

The order of the list has a meaning. Your overlay can put one shelf in the folder of another shelf, and then two globs match one file. `headwater check` gives that file to the most specific shelf alone. The script puts the most specific glob last, and each example takes the last glob that matches.

The script leaves out the `$schema` line of the export on purpose. The `remark` plugin of step 4 has a validator that does not know the 2020-12 dialect. With that line in a schema, it reports `JSON schema malformed` on each file, the correct files included.

### 2. Make one good file and one bad file

The examples use two decisions that `headwater new decision` wrote. This is the front matter of the good file, `docs/decisions/0001-store-attempts-in-postgres.md`:

```yaml
id: ACME-DR-0001
status: draft
status_since: 2026-12-26
summary: "The queue keeps every delivery attempt in Postgres, so a retry survives a restart."
last_verified: 2026-12-26
provenance:
  warrant: asserted
  drafted_by: Sam Rivera
```

This is the front matter of the bad file, `docs/decisions/0002-queue-retries-in-redis.md`. Its `status` is not a state of the kind, and it has no `summary`:

```yaml
id: ACME-DR-0002
status: bogus
status_since: 2026-12-26
last_verified: 2026-12-26
provenance:
  warrant: asserted
  drafted_by: Sam Rivera
```

### 3. Check the files with Python

This example ran with Python 3.12.3, `jsonschema` 4.26.0 and PyYAML 6.0.3. Make `check_front_matter.py` at the root of your repository. This file is the whole configuration:

```python
# check_front_matter.py
import fnmatch, glob, json, pathlib, sys
import yaml
from jsonschema import Draft202012Validator

skipped = sys.argv[1:]  # globs that this script does not read
schema_of = {}
for binding in json.load(open("schemas/bindings.json")):
    # The most specific glob is last, so it decides for a file that two globs match.
    for path in glob.glob(binding["path"], recursive=True):
        schema_of[pathlib.Path(path).as_posix()] = binding["schema"]
files = errors = 0
for path, schema in sorted(schema_of.items()):
    if not path.endswith(".md") or any(fnmatch.fnmatch(path, s) for s in skipped):
        continue
    try:
        text = open(path, encoding="utf-8-sig").read()
        if not text.startswith("---\n"):
            continue
        files += 1
        front_matter = yaml.safe_load(text[4:].split("\n---", 1)[0])
    except Exception as error:  # an unreadable path, or a value that PyYAML cannot build
        errors += 1
        print(f"{path}: not readable: {type(error).__name__}: {str(error).split(chr(10))[0]}")
        continue
    for error in Draft202012Validator(json.load(open(schema))).iter_errors(front_matter):
        errors += 1
        where = "/".join(map(str, error.path)) or "(root)"
        print(f"{path}: {where}: {error.message}")
print(f"{files} files, {errors} errors")
sys.exit(1 if errors else 0)
```

The script reports a file that it cannot read, and it goes on to the next file. Two cases are stricter than `headwater check`. The script reports a folder whose name ends in `.md`. PyYAML refuses a date that is not in the calendar, such as `2026-13-45`, also under a key that your taxonomy does not declare.

Install the two packages and run the script:

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
python3 -m venv .venv
.venv/bin/python -m pip install jsonschema==4.26.0 PyYAML==6.0.3
.venv/bin/python check_front_matter.py
```

With the good file alone, the last command exits with status 0:

```text
1 files, 0 errors
```

With the bad file added, it exits with status 1:

```text
docs/decisions/0002-queue-retries-in-redis.md: status: 'bogus' is not valid under any of the given schemas
docs/decisions/0002-queue-retries-in-redis.md: (root): 'summary' is a required property
2 files, 2 errors
```

### 4. Check the files with remark

This example ran with Node.js 22.22.1 and the versions that the install command pins. [`remark-lint-frontmatter-schema`](https://github.com/JulianCataldo/remark-lint-frontmatter-schema) is the plugin that reads a schema.

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
npm install --save-dev --save-exact --ignore-scripts remark-cli@12.0.1 remark-frontmatter@5.0.0 remark-lint-frontmatter-schema@3.15.4 remark-language-server@3.0.0
```

Step 5 needs `remark-language-server`, and this step does not. Commit `package.json` and `package-lock.json`, and put `/node_modules/` in `.gitignore`. On 2026-12-26, `npm audit` counted 14 known vulnerabilities in this set, 11 moderate and 3 high. Read that report before you install the set where it reads files that you do not trust.

Make `.remarkrc.mjs` at the root of your repository. This file is the whole configuration:

```js
// .remarkrc.mjs
import { readFileSync } from 'node:fs';
import frontmatter from 'remark-frontmatter';
import schema from 'remark-lint-frontmatter-schema';

const url = new URL('./schemas/bindings.json', import.meta.url);
// The plugin takes the last glob that matches, and the most specific one is last.
// Each './' makes a different key for the same file, so no glob loses its place.
const schemas = Object.fromEntries(
  JSON.parse(readFileSync(url, 'utf8')).map((one, i) => ['./'.repeat(i) + one.schema, [one.path]]),
);

export default { plugins: [frontmatter, [schema, { schemas }]] };
```

Run it on the good file:

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
npx remark --frail --no-stdout docs/decisions/0001-store-attempts-in-postgres.md
```

It exits with status 0:

```text
docs/decisions/0001-store-attempts-in-postgres.md: no issues found
```

Then run it on the directory, which has the bad file:

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
npx remark --frail --no-stdout docs
```

`--frail` makes a warning fail the command, so it exits with status 1:

```text
docs/decisions/0001-store-attempts-in-postgres.md: no issues found
docs/decisions/0002-queue-retries-in-redis.md
         warning Must have required property 'summary' • /repo/schemas/decision.json • #/$defs/decision/required  frontmatter-schema remark-lint
3:9-3:14 warning Must be array • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/1/type  frontmatter-schema remark-lint
3:9-3:14 warning Must be equal to one of the allowed values: `draft`, `current`, `superseded`, `deprecated`, `discharged` • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/2/enum frontmatter-schema remark-lint
3:9-3:14 warning Must be object • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/0/type  frontmatter-schema remark-lint
3:9-3:14 warning Must match a schema in anyOf • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf  frontmatter-schema remark-lint

docs/decisions/README.md: no issues found
docs/index.md: no issues found

⚠ 5 warnings
```

The output here has no color and fewer spaces, and `/repo` is in place of the path of the repository. These five warnings are two defects. The schema admits a `status` in one of three shapes, and the plugin prints a warning for each shape that did not match. Read the warning that lists the permitted values.

### 5. See the same findings in Neovim

This example ran with Neovim 0.11.5 and `remark-language-server` 3.0.0. The server reads `.remarkrc.mjs`, so do step 4 first. Make `remark.lua` at the root of your repository, or put its text in your own `init.lua`:

```lua
-- remark.lua
vim.lsp.config('remark_ls', {
  cmd = { 'node_modules/.bin/remark-language-server', '--stdio' },
  filetypes = { 'markdown' },
  root_markers = { '.remarkrc.mjs' },
  settings = { remark = { requireConfig = true } },
})
vim.lsp.enable('remark_ls')
```

`cmd` is a path from the directory where you start Neovim, so start it at the root of your repository:

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
nvim -u remark.lua docs/decisions/0002-queue-retries-in-redis.md
```

The editor marks line 1, and `:lua vim.diagnostic.setloclist()` lists the findings. They change while you type, before you save the file.

To see the same result with no screen, put this in `probe.lua`. It waits for the server and prints what the editor holds:

```lua
-- probe.lua
vim.wait(20000, function() return #vim.lsp.get_clients({ bufnr = 0 }) > 0 end)
vim.wait(8000, function() return #vim.diagnostic.get(0) > 0 end)
local found = vim.diagnostic.get(0)
local clients = #vim.lsp.get_clients({ bufnr = 0 })
io.stdout:write(('%s: %d client, %d diagnostics\n'):format(vim.fn.expand('%'), clients, #found))
for _, one in ipairs(found) do
  local first = one.message:match('[^\n]+')
  io.stdout:write(('%d:%d %s\n'):format(one.lnum + 1, one.col + 1, first))
end
```

<!-- headwater allow=surface.command.undeclared scope=block until=2027-12-31 reason=accepted_deviation note=the owner ruled on #2787 that this guide shows the export with specific tools. No step of Headwater needs this one, so its author left it off the consumer surface -->

```sh
nvim --headless -u remark.lua docs/decisions/0001-store-attempts-in-postgres.md -c 'luafile probe.lua' -c 'qa!'
nvim --headless -u remark.lua docs/decisions/0002-queue-retries-in-redis.md -c 'luafile probe.lua' -c 'qa!'
```

The good file gives this:

```text
docs/decisions/0001-store-attempts-in-postgres.md: 1 client, 0 diagnostics
```

The bad file gives this:

```text
docs/decisions/0002-queue-retries-in-redis.md: 1 client, 5 diagnostics
1:1 Must have required property 'summary' • /repo/schemas/decision.json • #/$defs/decision/required
1:1 Must be object • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/0/type
1:1 Must be array • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/1/type
1:1 Must be equal to one of the allowed values: `draft`, `current`, `superseded`, `deprecated`, `discharged` • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf/2/enum
1:1 Must match a schema in anyOf • /repo/schemas/decision.json • #/$defs/decision/properties/status/anyOf
```

`1 client` says that the server started. A line with `0 client` says that nothing read the file, so its `0 diagnostics` is no result. Neovim puts all five at line 1, column 1, where `remark` gives the position of `status`.

### 6. Keep the schemas in step with the taxonomy

The files in `schemas/` are copies, and a change of your taxonomy makes them old. After each `headwater taxonomy resolve`, run the three commands of step 1 again, and commit `schemas/` with the lock. The script removes the schemas that `bindings.json` names before it writes the new ones, so no schema stays for a kind that you removed. It removes no other file.

Commit `schemas/`, and do not commit the export. The export counts your documents, so each new document changes it. The files in `schemas/` hold no count, so a new document leaves them as they are.

In CI, make the files again and compare them with the commit. This workflow does that and then runs the check of step 3. Save it as `.github/workflows/front-matter.yml`: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the workflow file is in the repository of the adopter, which is the CI forge integration point -->

```yaml
name: front matter
on: [push, pull_request]
permissions:
  contents: read
jobs:
  front-matter:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - name: Install headwater
        run: |
          curl -fsSL -o headwater.tar.gz https://github.com/headwater-ai/headwater/releases/download/v0.20.2/headwater-v0.20.2-x86_64-unknown-linux-musl.tar.gz
          echo "5f9134254f9d4f966521b5bc2b3f96077b9ef3a33f4e10fd66ade1d85f702b6b  headwater.tar.gz" | sha256sum -c -
          mkdir -p "$HOME/.local/bin"
          tar -xzf headwater.tar.gz -C "$HOME/.local/bin" headwater
      - name: The schemas are what the taxonomy exports
        run: |
          "$HOME/.local/bin/headwater" export --format jsonschema > export.json
          python3 split_schema.py schemas < export.json
          rm export.json
          git add schemas
          git diff --cached --exit-code -- schemas
      - name: The front matter matches the schemas
        run: |
          python3 -m venv .venv
          .venv/bin/python -m pip install jsonschema==4.26.0 PyYAML==6.0.3
          .venv/bin/python check_front_matter.py
```

The digest in the first step is the one that release 0.20.2 gives for its archive. When you change the version, change the digest in the same edit.

The comparison fails in three cases. A schema is not what your lock exports, nobody committed a schema, or a schema is for a kind that you removed.

To use `remark` in place of the script, put these two commands in the last step:

```yaml
        run: |
          npm ci --ignore-scripts
          npx remark --frail --no-stdout docs
```

The `run:` lines of the workflow ran in a clean `ubuntu:24.04` container, and the two `remark` commands ran in a clean `node:22` container. No hosted runner of GitHub ran this file.

## What a schema does not see

A schema reads the front matter of one file, and nothing else. Keep `headwater check --strict` in your CI, because a file that these tools pass can still fail there. [The CI guide](wire-headwater-check-into-your-own-workflow.md) shows how to add it.

- **No link between documents.** A `supersedes` that names a document you do not have passes the schema. `headwater check` reports it.
- **No body.** A missing `## Decision` section passes.
- **No date and no identifier.** The schema of this package requires `status_since` and states nothing about its value, so `status_since: yesterday` passes. `headwater check` reports it as `facet.value.not_of_type`.
- **No file without front matter.** The script and `remark` say nothing about such a file. `headwater check` lists it as `untyped`, or as a generated index.
- **No hidden file.** The script skips a file or a folder whose name starts with a dot, and `remark` applies no schema to it. `headwater check` reads it.
- **No file with an open block.** When the closing `---` is missing, `remark` says nothing, and the script reads the text to the end of the file as front matter. `headwater check` reports the file as `census.entry.unread`.
- **No document that states no kind, on a shelf with more than one kind.** The schema of that shelf selects by the discriminator. When the front matter has no discriminator, the schema selects nothing, and a `status` of `bogus` passes. `headwater check` reports it as `shelf.discriminator.unresolved`.
- **No exclusion.** `headwater:bindings` does not carry the `exclude` list of `corpus` in `.headwater/taxonomy.yml`. Exclude the same paths in each tool. The script takes globs as arguments, for example `check_front_matter.py 'docs/decisions/vendor/**'`. `remark` reads the same glob from a line of a `.remarkignore` file.
- **No finding that you accepted.** `headwater check --strict` passes a finding that `headwater infer --write` recorded as adoption debt, and a finding that a `headwater allow=` directive hides. The schema knows neither, so these tools report the defect and exit with status 1. Repair those files before you make a tool of this guide a required check, or skip them in the tool.

The export names its own omissions in its `loss_set` member, with a reason for each one. Read that list in your own export, because it depends on your taxonomy. [The export contract](../interfaces/headwater-export.md) says what its entries mean.

## How to know it worked

Do these three things in order, on a branch:

1. Run the script of step 3, or `npx remark --frail --no-stdout docs`. On the good file of step 2, it exits with status 0. When it reports a file of your own that `headwater check` passes, read the limits above on exclusions and accepted findings. For the script, read also the two cases in step 3.
2. Change the `status` of one decision to `bogus`, and run it again. It exits with status 1 and names the file. Change the value back.
3. Commit `schemas/`. Then change what a kind requires in `.headwater/overlay.yml`, for example with the two lines below in place of `add: {}`, and run `headwater taxonomy resolve`. If your overlay is a block of `.headwater/taxonomy.yml`, write the lines there, four spaces further in ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). Do step 1 again. `git diff --exit-code -- schemas` now exits with status 1 and shows the new required member.

```yaml
add:
  kinds.decision.facets.require: [title]
```
