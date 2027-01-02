---
id: HW-IFACE-headwater-init
status: current
status_since: 2026-09-06
summary: "How to start a corpus by writing a consumer declaration and an overlay from tree evidence and interview prompts."
last_verified: 2026-09-25
title: "headwater init"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/corpus_root.rs
    - engine/crates/cli/src/ignore_file.rs
    - engine/crates/cli/tests/init.rs
    - engine/crates/cli/tests/init_ignore.rs
    - engine/crates/cli/src/harness*.rs
    - engine/crates/cli/harness/**
    - engine/crates/cli/tests/init_harness*.rs
  traces_to:
    - HW-DR-0188
    - HW-DR-0189
    - HW-DR-0192
---

# headwater init

## Synopsis

    headwater init [--corpus <dir>] [--package <name>] [--git [--git-config]] [--harness [--for <tool> | --check]] [--root <path>]
    headwater init --harness --plugin <dir> [--check]

The command writes `.headwater/taxonomy.yml` and `.headwater/overlay.yml` for a repository with no consumer declaration. It also writes `.headwater/.gitignore`, which keeps the files that a repository does not commit out of `git status`. With `--git`, it also writes the `.gitattributes` lines that the merge driver needs. With `--harness`, it also writes the skills, the agent and the hook entries that Headwater ships for an agent harness. With `--for`, it writes only the files that one agent tool reads. With `--plugin`, it writes that set as an agent plugin into one folder, and it writes nothing else.

## Description

It proposes the corpus root from the top-level directories of the repository, unless `--corpus` supplies one. It uses `headwater/standard` unless `--package` supplies a package name.

**The proposal follows three rules** ([#2392](https://github.com/headwater-ai/headwater/issues/2392)):

1. A directory named for documentation wins. Its name, compared without ASCII case, is `docs`, `doc` or `documentation`, and it holds at least one Markdown file. Where more than one such directory holds Markdown, the directory with the most Markdown wins. On a tie, the name earlier in that list wins, and then the lower name in byte order.
2. Where no directory has such a name, the directory with the most Markdown files wins.
3. A tie in the count goes to the lower name in byte order. So the answer does not depend on the order in which the file system lists the directories.

The count is of the files under the directory whose name ends in `.md`, in lower case, at all depths. That is the test by which the census reads a file as Markdown, so a `.mdx`, `.markdown` or `.MD` file does not count. It follows no symbolic link, as the census does not. The command never proposes or counts `node_modules`, `vendor`, or a directory whose name starts with `.`. It skips them at every depth, so it reads no `node_modules` under a package of a monorepo. A tool fills those with Markdown that the repository does not own.

**What it prints.** Under `what this read off the tree`, the line `corpus root <dir>` names the root. Where only one directory holds Markdown, that line is all. Where more than one does, the line also gives the count and the rule that chose the directory. A line `also found:` follows, with each other directory and its count, by count and then by name. It names five directories at most and then `and <N> more`. A last line tells the adopter to edit `corpus.root` in `.headwater/taxonomy.yml` to change the root:

    what this read off the tree
      corpus root docs (14 Markdown files), the directory named for documentation
        also found: packages (48), docker (1)
        to change it, edit `corpus.root` in `.headwater/taxonomy.yml`

With `--corpus`, the command weighs nothing and prints the root alone.

**A corpus root that is the repository root gets a live exclusion list.** Such a root also holds files that tools write. So `init` declares an exclusion for the folder of git and for the installed packages. It declares one also for each folder that `--harness` writes a skill or an agent into, under any `--for`. Each exclusion states its reason. The folder that you name with `--plugin` is not on the list. The census counts those files as `excluded`, and it reports none of them as an untyped document. The list is under `corpus:` in the declaration, and it is yours to edit. For any other root, `init` writes only one example exclusion, in comments. A repository that already has a declaration gets no change from a later release, so add the entries by hand there.

It writes questions that the tree cannot answer into the overlay. The second question asks for one corpus namespace. The answer is one line of the declaration, `namespace` under `corpus:`, and `init` writes that line as a comment. Every identifier scheme that states no namespace of its own takes that value, in the package and in every bundle that the corpus selects later. It does not resolve the taxonomy, fetch a package or write a lock.

**It prints the steps that are left, in one order** ([HW-DR-0170](../decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md)). The order is `vendor`, one namespace line in the declaration, and `resolve`, as numbered lines that a reader can type. The namespace line is absent where a namespace is already stated, or where nothing in the package, the selected bundles and the overlay waits for one. Where the package is `headwater/standard`, the `vendor` step names the address and the digest of its last release. Where no package is installed, a line says that a package directory copied by hand takes the place of the `vendor` step, and that the reader then writes its version over `version: 0.0.0`. `vendor --expect` writes both the digest and the version, so the vendor route needs no edit of the `taxonomy:` block. Where the package is already installed, the command says that nothing is pinned. It prints the `digest:` line from the release record of the package, and it tells the reader to compare that value with the digest that the publisher printed. It never writes that digest itself, because a package copied by hand carries the same record ([HW-DR-0022](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md)).

The declaration states the engines that the corpus asks for, on one top-level `engine` line. The value is the caret range of the engine that ran `init`. For engine 0.5.x the line is `engine: ">=0.5 <0.6"`, and for engine 1.4.x it is `engine: ">=1.4 <2"`. A later engine outside that range says so on every run, and `headwater check --strict` fails on it. Move the line when you take a newer engine on purpose. [Distribution and federation](../spec/distribution-and-federation.md#consuming) states the key.

### The files that git ignores

The engine writes files that a repository does not commit. `init` appends one line for each such file to `.headwater/.gitignore`, under a comment that names the verb ([#2733](https://github.com/headwater-ai/headwater/issues/2733)).

| Line | When it is owed |
|---|---|
| `/capture-cost.jsonl` | Always. [`headwater new`](headwater-new.md) appends its readings to that file. |
| `/corpus.json` | Where `.headwater/taxonomy.yml` states `descriptor: {committed: false}`, as [a descriptor that is not committed](headwater-generate.md#a-descriptor-that-is-not-committed) describes. |

Each pattern is relative to `.headwater/`, so a corpus root in a folder of the repository gets the same lines.

**The step runs when `init` binds the repository, and again on each `init --git`.** So a repository that an earlier release bound gets the lines from `headwater init --git`. A repository that adds the `descriptor` statement later runs that command too. `--harness` alone on a bound repository does not run the step.

**A line that would hide a committed file is never written.** The step writes no line for a path in two cases, and it prints one sentence that says so:

- Git tracks the path. A repository that commits the file today sees no change.
- A line in a `.gitignore` of the repository already decides the path. The pattern can be of any form, ignored or negated. A pattern in `info/exclude` or in the file that `core.excludesFile` names does not count, because it is a setting of one clone.

**To commit the capture-cost log, write `!/capture-cost.jsonl` in place of `/capture-cost.jsonl`.** Do this in `.headwater/.gitignore`. `git add` then takes the log, and no later run adds the line again. If you only delete the line, the next `headwater init --git` writes it again, unless git tracks the log by then. The decision is yours: a repository that commits the log can recompute what [`headwater capture`](headwater-capture.md) reports from every machine.

The step keeps every other line byte for byte, and a second run writes nothing. The step never deletes a line. It refuses a `.headwater/.gitignore` that is a directory, a symbolic link or not UTF-8, and leaves it as it was. It also writes nothing where the declaration does not load or its `descriptor` block is refused. Each refusal is on standard error. The rest of the command still runs, and the exit status is 1.

The step asks `git ls-files` and `git check-ignore`. Outside a git repository, it reads the root `.gitignore` and `.headwater/.gitignore` by hand. It expands no pattern there. So a negated pattern with a glob character counts as a line for the path, unless the text before that character rules it out. A machine with no git gets the same result there. Inside a repository where git does not answer, or is not installed, the step writes no line, names the reason on standard error and exits 1.

`.headwater/cache/.gitignore` is a separate file. [`headwater check`](headwater-check.md#files) writes it, also in a tree where `init` never ran.

### The git step

`--git` is the step that makes a merge safe for the derived files of the repository. It appends one line of the form `<path> -merge` to `.gitattributes` for each fold that a producer the tree holds writes. `headwater taxonomy resolve` writes `.headwater/taxonomy.lock`, which carries a digest over its whole text and is always a fold. `headwater generate` writes each file that carries the generated-file marker. Such a file is a fold only where its opening states a count or a digest. [`headwater derived`](headwater-derived.md) computes that shape. It keeps every other line of `.gitattributes` byte for byte, and it writes no line that the file already declares. So a second run writes nothing. The step asks `git check-attr` for the attributes. Where git does not answer, the step reads the root `.gitattributes` alone and reads no nested `.gitattributes`. A nested file that the step did not read can already declare a path below its directory. So the step writes no line for that path. It names each such path and the nested file on standard error. A `<path> merge=headwater-regenerate` line that an earlier release committed gets a `-merge` line after it, and git takes the later line.

**The step also gives the files under `.headwater/` LF line ends.** It appends the line `.headwater/** eol=lf` to the root `.gitattributes`, under a comment that names the step ([#2224](https://github.com/headwater-ai/headwater/issues/2224)). Git then stores each file under `.headwater/` with LF line ends and checks it out with LF in every clone. A clone with `core.autocrlf=true`, which Git for Windows sets by default, gets LF there too. The step first asks `git check-attr` whether a line already sets `eol` for the lock, the declaration or the overlay. A line in any attributes file counts, by any pattern and in any form, `!eol` included. Where one does, the step writes no line. Git takes the later of two lines, so the line of the step would override the line of the adopter. So a second run writes nothing. Outside a git repository, the step reads the root `.gitattributes` and `.headwater/.gitattributes` by hand. There, a glob pattern that names `eol` counts as a line for the path. Inside a repository where git does not answer, the step writes no line. It names the reason on standard error and exits 1. The lock does not need the line to stay fresh, because [`headwater check`](headwater-check.md) reads a lock source with CRLF line ends as LF. The line keeps the bytes of each clone the same. So a diff or a digest outside the engine agrees with the clone that wrote the file. Only `--git` writes the line, because each other write of `.gitattributes` by this verb is part of that step.

**The committed line needs no configuration, and that is why it is `-merge`.** Under `-merge`, git keeps the current side, writes no conflict marker and records a conflict. Every clone does this. Git reads a driver that no configuration defines as an ordinary text merge ([#1058](https://github.com/headwater-ai/headwater/issues/1058)). So a committed `merge=headwater-regenerate` line gave a clone without the configuration a silent text merge of each fold.

**A forge does not read the attribute.** We measured this on GitHub on 2026-09-24. A pull request that moved a `-merge` path showed as mergeable, and its test merge held the edits of both branches. A check of the merged tree in CI is what covers the forge. [The adopter's CI guide](../how-to/wire-headwater-check-into-your-own-workflow.md#make-it-cover-a-merge) names the two branch settings that the cover needs.

**A generated file that is one record per entity takes no line.** Each row names one document, so two branches that each add a document write two rows. A text merge of them is what the producer writes over the merged tree. [#1058](https://github.com/headwater-ai/headwater/issues/1058) measured this over every generated file of the repository that maintains this engine. A `-merge` on such a file would stop every pair of branches that each add a document.

**An append-only store takes a `merge=union` line.** The engine writes two stores. `headwater new` adds one line to `.headwater/capture-cost.jsonl` for each document that it writes. `headwater taxonomy audit` adds one line to `.headwater/adoption.jsonl` when it records. A line in a store depends on no other line, so the union of two branches is what each writer would write ([`headwater derived`](headwater-derived.md) states this shape). Without the line, two branches that each ran `headwater new` conflict on a file that no person edited. The step writes the line for each store, also when the store does not exist yet. It writes no line for a store whose merge attribute a line already names. That line can be in any `.gitattributes` or in `info/attributes`, and it can name the store by its path or by a pattern. It can be in any form: `merge`, `-merge`, `!merge`, `merge=<value>` or `binary`. Git obeys the later of two lines, so a union line after the owner's line would override it. The step asks git. Git answers also for a store that does not exist yet and for a root below the top of the repository. A space, a quote or a glob character in the name of a directory above the root does not change the answer. Where git is there and does not give that answer, the step writes no store line, names the reason on standard error and exits 1. Where git does not answer, the step reads the root `.gitattributes` alone, and it writes no store line where a pattern there names a merge. The step writes no override for a store, because no producer rebuilds a store and the driver has nothing to run.

**The set is computed from the tree, so the step runs after the first `headwater generate`.** When the repository is first bound, no producer has written a file yet, and the set holds the lock alone. On a repository that is already bound, `--git` skips the declaration and the overlay. It then does the git step and [the ignore step](#the-files-that-git-ignores), and nothing else. Run it again when a producer starts to write a new file. [`headwater derived`](headwater-derived.md) names each producer output that carries no line.

**Only a producer that the tree holds gives a line.** The step reads the set that [`headwater derived`](headwater-derived.md) computes, and that set holds only the outputs of the producers the tree holds. Every tree holds the three verbs. The other producer is a test run of the repository that maintains this engine. A tree holds the test run only where it carries the engine workspace. An adopter's tree usually does not, so the step writes no line for it.

**The step prints the two `git config` lines and the override lines, and it writes them only under `--git-config`.** Git takes no merge driver from a repository without the consent of the clone. The lines are `git config merge.headwater-regenerate.name "regenerate a derived artifact"` and `git config merge.headwater-regenerate.driver "headwater merge-driver %O %A %B %P"`. The driver line names a verb of the binary and no file of the tree, so the step writes no shim. [`headwater merge-driver`](headwater-merge-driver.md) states what the driver does.

The override is one line of the form `<path> merge=headwater-regenerate` for each derived file, in the file that `git rev-parse --git-path info/attributes` names. That file wins over `.gitattributes` in this clone alone, so the conflict then names the command that rebuilds the file. The step writes the override only after both `git config` lines succeed. An override without the configuration names an undefined driver, and git then does a text merge again. In a linked worktree, git names the file in the common directory, so one override serves every worktree of the clone.

**A clone that already names the driver gets the override without `--git-config`.** An earlier release committed `merge=headwater-regenerate` and wrote no override. In a clone that ran that release with `--git-config`, the new `-merge` line would deselect the driver in silence. So where `git config merge.headwater-regenerate.driver` already has a value, the step writes the override too, and it says so. The migration from an earlier release is one command: run `headwater init --git` again in each configured clone.

**No step reaches a merge that comes before the override.** Git runs no hook before a merge. A clone can set the two `git config` lines by hand and merge before any run writes the override. That merge reads the committed `-merge` alone. Each fold conflicts with the current side in place, and no message names the producer. A repository whose hooks write the override on checkout, merge and commit has the same gap until the first of those hooks runs. Run `headwater init --git` after the `git config` lines and before the first merge.

### The harness step

`--harness` writes the agent support that Headwater ships: four skills, one agent, seven hook entries and one MCP server entry. An agent harness reads these files from the repository. Each file tells an agent which verb to run at one moment of the work. The text of each file is compiled into the binary, so a release of the binary and its set are one version. Two lines of the declaration change the text of a file. Where it names [a policy file](#the-policy-file-of-the-adopter), the `headwater-orient` skill also holds the path of that file. Where it states `harness: copilot-cli`, the agent holds no `effort` line. No file of the set names a kind, an identifier, a path or a decision of the corpus that maintains this engine. A file reads what it needs from the lock of the repository or from a verb.

With no selection, the step writes each skill at two paths and the agent at one. A repository that uses one agent tool can [select it](#one-agent-tool), and the step then writes only the files that this tool reads. Claude Code reads `.claude/skills/` and `.claude/agents/`. Copilot reads both directories too, and it reads its own agents from `.github/agents/`. The step writes an agent there only for a repository that selects `copilot-cli`. Codex reads `.agents/skills/`. Codex reads its agents from `.codex/agents/*.toml`, and the step writes no such file. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=these are paths headwater init --harness writes into the repository of the adopter -->

| File | Selections that hold it | Path the step writes |
|---|---|---|
| the `headwater-orient` skill | `claude-code` | `.claude/skills/headwater-orient/SKILL.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater-orient` skill | `copilot-cli`, `codex` | `.agents/skills/headwater-orient/SKILL.md` |
| the `headwater-authoring` skill | `claude-code` | `.claude/skills/headwater-authoring/SKILL.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater-authoring` skill | `copilot-cli`, `codex` | `.agents/skills/headwater-authoring/SKILL.md` |
| the `headwater-taxonomy` skill | `claude-code` | `.claude/skills/headwater-taxonomy/SKILL.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater-taxonomy` skill | `copilot-cli`, `codex` | `.agents/skills/headwater-taxonomy/SKILL.md` |
| the `headwater-sweep` skill | `claude-code` | `.claude/skills/headwater-sweep/SKILL.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater-sweep` skill | `copilot-cli`, `codex` | `.agents/skills/headwater-sweep/SKILL.md` |
| the `headwater-maintainer` agent | `claude-code` | `.claude/agents/headwater-maintainer.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater-maintainer` agent | `copilot-cli` | `.github/agents/headwater-maintainer.agent.md` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the hook entries, in the settings file of Claude Code | `claude-code` | `.claude/settings.json` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the hook entries, in a hook file of the Copilot CLI | `copilot-cli` | `.github/hooks/headwater.json` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |
| the `headwater` MCP server | `claude-code`, `copilot-cli` | `.mcp.json` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path the step writes for the adopter --> |

**Six hook entries call `headwater hook`, and the step writes no script.** [`headwater hook`](headwater-hook.md) states what each moment does, what it prints for each harness, and what the entry prints with no engine. The seventh entry is on `SessionStart`. It calls no verb, and it says one time that no engine was found ([the output with no engine](headwater-hook.md#the-output-with-no-engine)). That page also states what `.claude/hooks/lib.local.sh` can extend. The step never writes, edits, removes or refuses that file. The step writes the hook entries in the settings file of Claude Code, which the Copilot CLI reads too. For a repository that selects `copilot-cli`, it writes entries for the same events to `.github/hooks/headwater.json` and not to the settings file. Their commands name `.github/hooks/` as the place of `lib.local.sh`, as [one agent tool](#one-agent-tool) states. That file is a hook file of the Copilot CLI. It writes none for Codex, and [HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md) holds the configuration that Codex still needs. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file the adopter writes to extend the hooks -->

**The shipped maintainer agent names no `model`**, so it runs on the model of the agent that dispatches it. Claude Code and the Copilot CLI write model identifiers differently. The `task` dispatch of the Copilot CLI fails on a model that it does not have. Claude Code alone reads `effort`, and the Copilot CLI writes a warning for it at each start ([#2553](https://github.com/headwater-ai/headwater/issues/2553)). So the front matter of a copy depends on its reader:

- Each copy carries `name`, `description` and `tools`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a member of the front matter and not a folder -->
- The copy under `.claude/agents/` also carries `effort`. The step writes that copy with no selection and under `claude-code`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- The copy in the folder that `--plugin` writes also carries `effort`.
- The copy under `.github/agents/`, which the step writes under `copilot-cli`, carries no `effort`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

Under `codex`, the step writes no agent. Claude Code and the Copilot CLI read one plugin folder, so the copy there keeps the line. The Copilot CLI therefore still writes the warning for the copy of the plugin. It also writes it for a copy under `.claude/agents/`. A repository whose team uses the Copilot CLI alone states `harness: copilot-cli`, and the step then writes the copy with no `effort`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**The last line of each Markdown file records that the step wrote it.** The line is `<!-- installed by headwater init --harness, digest sha256:<hex> -->`. The digest is over every byte before that line. The step decides each path before it writes any path:

- When the path holds no file, the step writes the file.
- When the file holds the bytes of this release, the step writes nothing. So a second run writes nothing.
- When the file ends with the line and the digest agrees with the bytes before it, the step wrote the file. An earlier release wrote it, or this release wrote it for another value of [`harness_policy`](#the-policy-file-of-the-adopter). Nobody edited it since. The step writes the text of this release over it.
- In every other case, somebody edited the file or another tool wrote it. The step names the path on standard error, writes no file of the set, and exits 1. Move the file away, or delete it, and run the step again.

**A JSON file holds no record line, so the step merges its entries into it.** `.claude/settings.json`, `.github/hooks/headwater.json` and `.mcp.json` also hold the entries of the adopter. The step reads the file, and it adds each of its entries that the file does not hold: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files headwater init --harness merges into the repository of the adopter -->

- A hook entry is present when a group of the same event and the same `matcher` holds a hook with the same `command`. The step adds a missing hook to the end of that group, or adds a new group to the end of the event.
- The `headwater` member of `mcpServers` is present when it equals the entry of this release. It calls `headwater mcp` on the `PATH`.
- The step replaces the `command` of a hook entry that an earlier release wrote, and the entry keeps its place and its `timeout`. It knows such an entry by the full text of the command. When the same hook is there twice, it removes the second one. Four earlier forms exist. Each release from 0.7.0 to 0.16.1 wrote a command that called a script. Release 0.17.0 and release 0.18.0 each wrote a form of their own. The releases from 0.19.0 to 0.21.1 wrote the fourth. Three entries of 0.17.0 hold the line for no engine with the public address alone ([HW-DR-0189](../decisions/0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md)). Each entry of 0.17.0 and of 0.18.0 passes on the status of a `lib.local.sh` that does not load. So the step replaces all of them ([#2605](https://github.com/headwater-ai/headwater/issues/2605)). In the fourth form, the entry of the write hook after an edit names the event before the edit ([#2890](https://github.com/headwater-ai/headwater/issues/2890)). The step replaces that entry alone. So an adopter of any release from 0.7.0 to 0.21.1 runs `headwater init --harness` one time after the upgrade, and each hook still has one entry.
- The step changes no other entry, and it reorders none. When it changes the file, it writes the whole file again, indented by two spaces, with every member in its original order.
- `.github/hooks/headwater.json` is one object with two members: `"version": 1`, and then `hooks`. The `hooks` member holds the same events, and the same `matcher`, `command` and `timeout` members, as the `hooks` member of the settings file. Each `command` is the same text, byte for byte. When the file lacks `version`, the step adds it as the first member. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- The step reads an empty file, or one that holds only the white space of JSON, as an empty object. It reads each other file as JSON, and a string that you wrote is the same string after the step writes the file. It refuses a file that it cannot read as JSON, and it gives the reason. So a comment or a trailing comma stops the step. Three limits apply to valid JSON also. The step refuses a member that one object states twice, and an escape that is half of a surrogate pair. It also refuses more than 64 levels of nesting. It refuses a file that is not one JSON object, and a `headwater` member of `mcpServers` that differs from this release. It also refuses a `.github/hooks/headwater.json` whose `version` is not 1, because this release does not know that form. It names the path on standard error, writes no file of the set, and exits 1. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

So a second run writes nothing. A hook entry whose command somebody edited is an entry of the adopter. The step keeps it and adds its own. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files headwater init --harness merges into the repository of the adopter -->

**One file behind two of these paths is a supported layout.** A symbolic link can make `.mcp.json` and the file of the hook entries one file, with the link at either path. The file that the link leads to can be absent before the run. One run of the step leaves the seven hook entries and the `headwater` server in that file, beside the entries of the adopter. The link stays a link. The step prints one line for each of the two paths. `--check` then passes. The step does not test whether an agent tool accepts the joined file. ([#2717](https://github.com/headwater-ai/headwater/issues/2717)) <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**The step tests each write to a file of the set before it makes the first one.** Where the test finds a path that cannot take its write, the step names that path on standard error and exits 1. It then changes no file of the set and does not write the line of `--for`. Two examples are a read-only file that needs a change and a directory that takes no new file. A third is a link into a directory that is not there and that the step does not make. The test opens a file that is there and leaves it as it is. For an absent file, it makes an empty one, and then removes it with each directory that it made.

**The step refuses two paths that lead to one file and need different text.** A symbolic link or a hard link can join two files of the set, and a write to one then changes the other. The step finds this before the first write, names both paths on standard error, and exits 1. It does so also where the link leads to a file that the step has yet to write. A JSON file and a skill or an agent file always need different text. Two paths that need the same text can share one file, but the directory that a link leads to must be there or come from an earlier write. ([#2909](https://github.com/headwater-ai/headwater/issues/2909))

The test has limits. It opens no path that needs no change, and it reads only which file such a path leads to. `--check` tests no write, and it does not name two paths that share a file. On Windows, the step does not see that two hard links are one file. The declaration that `init` wrote before the harness step stays, and so does the work of the git step. The test does not find a disk that fills during the run, or a file that the step cannot remove. ([#2758](https://github.com/headwater-ai/headwater/issues/2758))

**A copy whose only difference is its line endings is the step's own.** Git can check out a file with `\r\n` in place of each `\n`, for example under `core.autocrlf=true` on Windows. Before the step decides a path, it reads each `\r\n` of the file as `\n`. So the step reads such a copy of this release as this release, in the cases above and under `--check`. A second run over it writes nothing. A `\r` that ends no line is a changed byte. The step always writes `\n`.

**`--check` writes nothing and reports.** It does not bind the repository and does no other step. It reads the paths of the table that [the selection](#one-agent-tool) holds. With no selection, it reads each path that a selection other than `copilot-cli` holds. It exits 0 when each of these files holds the bytes of this release, and each JSON file holds every entry of this release. Where the declaration names [a policy file](#the-policy-file-of-the-adopter), the bytes of this release for the `headwater-orient` skill include the reference to that file. When a path differs, is absent or lacks an entry, it names the path. It also names each [hook script of an earlier release](#the-hook-scripts-of-an-earlier-release) that the step would remove or refuse. When it names a path, it exits 1. In a repository that enables [the agent plugin](#the-agent-plugin), an absent path is no finding, and that section states the exception. A repository that commits the set can run `headwater init --harness --check` in CI, as it runs `headwater generate --check`.

On a repository that is already bound, `--harness` skips the declaration and the overlay and does the harness step alone. With `--git` too, it does the git step and then the harness step.

### The hook scripts of an earlier release

Each release from 0.7.0 to 0.16.1 wrote six scripts into `.claude/hooks/`: `intent.sh`, `read.sh`, `write.sh`, `touch.sh`, `review.sh` and `lib.sh`. This release has no use for them, and the step removes each one that nobody edited ([#1648](https://github.com/headwater-ai/headwater/issues/1648)). <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter -->

| What is at the path | The step | `--check` |
|---|---|---|
| Nothing | Does nothing | Passes |
| A script whose last line records the install, with a digest that agrees | Removes it and names it | Names it and exits 1 |
| A script that somebody edited: the digest does not agree, or there is no such line and an entry of an earlier release calls it | Names it, writes and removes nothing, and exits 1 | Names it and exits 1 |
| A script with no such line that no entry of an earlier release calls | Keeps it and names it | Passes |

**An edited script stops the step, because its change would be lost.** Put the change into `lib.local.sh`, which [each moment reads](headwater-hook.md#the-extension-of-a-repository). Then move the script away or delete it, and run the step again. The digest alone identifies a script, so the step recognizes the copy of each release. It reads each `\r\n` of a script as `\n` first. A script whose path goes through a symbolic link stays, and the step names it.

**The step also stops when another hook still uses a script that it would remove.** `sh` exits 2 on a script that is not there, and a harness reads 2 as a block. An entry can name the directory and the script in two parts, such as `cd .claude/hooks && sh review.sh`, and that counts too. So the step reads the other entries of `.claude/settings.json`, and the files `.claude/settings.local.json`, `.codex/hooks.json` and `.github/hooks/*.json`. It also reads each other script in `.claude/hooks/`. When one names a script to remove, the step names both files, writes and removes nothing, and exits 1. Change the entry to call `headwater hook`. A script of your own that reads `lib.sh` needs a copy of `lib.sh` under another name. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter -->

**A settings file that cannot be read stops the step too.** This occurs when the step would remove a script and `.claude/settings.json` is there but cannot be read, because that file can call the script. The step names the settings file and the reason, writes and removes nothing, and exits 1. This is also true where [the selection](#one-agent-tool) leaves that file out. Make the file readable, and run the step again. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter -->

**A script path that cannot be read stops the step, also when no script is there.** The step and `--check` look at the six paths under every selection. When they cannot read one, they cannot tell if a script is there. This occurs, for example, when they cannot search the directory `.claude/`. They name the first path that they cannot read and the reason, write and remove nothing, and exit 1. Correct the permissions, and run the step again. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter -->

**The step writes the settings file before it removes a script.** So a run that stops early leaves no entry that calls a missing script. When no file is left in `.claude/hooks/`, the step removes the directory too. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter -->

### One agent tool

A repository can name the one agent tool that it uses. The step then writes the files of that tool and no other, and `--check` holds those files and no other ([#2575](https://github.com/headwater-ai/headwater/issues/2575)). The selection is one top-level line of `.headwater/taxonomy.yml`:

    harness: copilot-cli

The value is `claude-code`, `copilot-cli` or `codex`. `init --harness` and `init --harness --check` both read the line, so a lint job repeats no flag. `headwater taxonomy resolve` reads it too, where [a projection names the tools that it is for](headwater-generate.md#agent-rules). The lock then records the tool. When the lock is for another selection, the step prints that `headwater taxonomy resolve` and `headwater generate` are owed. `--check` prints it too. That line reads the lock and not the rule files. So it stops after `headwater taxonomy resolve`, although `headwater generate` can still be owed. `headwater generate --check` holds the rule files. `headwater/standard` has such projections from version 6.0.0, so on that package each change of the selection owes both commands. Until you run them, `headwater check --strict` fails on `taxonomy.lock.stale`. Without the line, the step writes and holds each path of [the table](#the-harness-step) that a selection other than `copilot-cli` holds. The two paths under `.github/` are for `copilot-cli` alone. The second column of that table gives the selections that hold each path: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

| Selection | Files | What they are |
|---|---|---|
| none | 11 | every path of the table that is not under `.github/` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter --> |
| `claude-code` | 7 | the four skills under `.claude/skills/`, the agent and the two JSON files <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter --> |
| `copilot-cli` | 7 | the four skills under `.agents/skills/`, the agent under `.github/agents/`, the hook entries in `.github/hooks/headwater.json`, and `.mcp.json` <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter --> |
| `codex` | 4 | the four skills under `.agents/skills/` |

**Codex reads no other file of the set.** Its agents are `.codex/agents/*.toml`, its hooks are in `.codex/hooks.json`, and its MCP servers are in `.codex/config.toml`. The step writes none of them, and [HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md) holds the hook configuration that is owed.

**The Copilot CLI takes the copies under `.agents/skills/`.** It searches `.agents/skills/` before `.claude/skills/`, and the first skill of a name wins. So the selected copy is the one that it reads, also when another copy stays on disk. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**A repository that uses Claude Code and the Copilot CLI selects `claude-code`.** The Copilot CLI reads all seven of those files, and the repository keeps `.claude/`. The line takes one name and no list. A repository that uses the Copilot CLI and Codex selects `copilot-cli`, which holds the four files that Codex reads. A repository that uses Claude Code and Codex makes no selection. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**Under `copilot-cli`, no path that the step writes is under `.claude/`.** The agent goes to `.github/agents/headwater-maintainer.agent.md`, and the hook entries go to `.github/hooks/headwater.json`. Those are the paths that the Copilot CLI documents as its own ([HW-DR-0192](../decisions/0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md), [#2692](https://github.com/headwater-ai/headwater/issues/2692)). The agent file holds the text that `.claude/agents/headwater-maintainer.md` holds in another repository, without `effort` and the comment about it. Its record line holds the digest of its own text. So each path carries the name of the tool that reads it, and the step prints no line that says where the tool reads. A path of the step can still be a symbolic link into `.claude/`. The step then writes the file behind the link. One file stays where it is under every selection: `.mcp.json`, at the root of the repository. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**Under `copilot-cli`, the file that extends the hooks is `.github/hooks/lib.local.sh`.** Each command in `.github/hooks/headwater.json` names that directory, and no command there names `.claude/`. The entry and the verb read that one file, as [the extension of a repository](headwater-hook.md#the-extension-of-a-repository) states. They do not read `.claude/hooks/lib.local.sh`. When that file is there, the step and the check each print one line that names both paths. The step does not write, move or remove the file, and the line changes no exit status. Put what the file defines into `.github/hooks/lib.local.sh`, and remove the file. Until then its `hw_engine` and its `hw_local_review` do not run. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**A hook file with the commands of an earlier form gets the commands of this one.** The step replaces each command that it wrote there with the `.claude/hooks` directory, and it keeps each other entry. The check fails until the step runs. An entry of [the agent plugin](#the-agent-plugin) under the Copilot CLI ends where `.github/hooks/headwater.json` calls the same moment. So a `copilot-cli` repository that commits the set and also enables the plugin runs each moment one time. The exception is a repository whose settings file [keeps the hook entries](#one-agent-tool) because it shares a file with `.mcp.json`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**The Copilot CLI runs no hook entry of a repository in a folder that it does not trust.** Copilot CLI 1.0.129 skips the hook entries of the repository and `.mcp.json` in a folder that is not in its `trustedFolders`. It prints one warning, and the skills and the agent still load ([#2691](https://github.com/headwater-ai/headwater/issues/2691)). The step cannot see or change that setting. Trust the folder in the tool, or start one session with `--trust-folder`. Then the Copilot CLI reads all seven files of its selection.

**`--for <tool>` writes the `harness` line.** Where the declaration has no `harness` key, the step adds the line at the end of the file and keeps every other byte. Where the key already holds the same tool, the step leaves the declaration as it is. Where the key holds another tool, the step names both tools, writes nothing and exits 1. To change the tool, edit the line and run `headwater init --harness`. On a repository that is not bound yet, the step runs after the declaration is written.

**A selection that the step cannot read is refused, and never read as no selection.** That is a value that is not one of the three names, an empty value, a list, or a declaration that does not load. For a wrong value, the message says what the key holds and gives the three names. For a declaration that does not load, it gives the load error. The run then writes nothing, removes nothing and exits 1. Where no projection names the tools that it is for, the line selects nothing of the taxonomy and makes no lock stale. [`headwater check`](headwater-check.md) then does not report a wrong value. Where a projection names them, `headwater taxonomy resolve` refuses a wrong value too. `headwater check` then reports a lock that an earlier value made as `taxonomy.lock.stale`.

**The step removes a copy that the selection leaves out, when the step wrote it and nobody edited it.** Such a copy comes from an earlier run that wrote more files, or that wrote the files of another selection. The step first decides every path. When a selected path holds a file that the step did not write, it writes, removes and records nothing. The same is true when it refuses [a hook script of an earlier release](#the-hook-scripts-of-an-earlier-release). The step also stops, with nothing written or removed, when [the test of each write](#the-harness-step) finds a path that cannot take its write. Otherwise it writes the line of `--for`, then the files, and then it removes. It prints one line for each left-out copy that it found:

- A skill or an agent file that holds the bytes of this release, or that the step wrote before and nobody edited, is removed. A directory above it goes too when it is empty.
- A file that somebody edited, or that another tool wrote, stays. The Copilot CLI continues to read an edited skill under `.agents/skills/` before the copy of `claude-code`. Delete the file when nobody needs it.
- A file whose path goes through a symbolic link stays, and so does a file that a selected path also leads to. In a repository where `.agents/skills` links to `.claude/skills`, the two copies are one file. This item applies to the JSON files of the next two items also. Where one of them is a link to the other, the one file keeps its hook entries. The same is true where one of them and `.mcp.json` are one file. That is so under each selection, and under `codex` also, which selects none of the three. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- `.claude/settings.json` loses the hook entries of the step, which occurs under `codex` and under `copilot-cli`, unless the third item keeps the file. Each other entry stays, and the step removes the file when nothing is left in it. A hook entry whose command somebody edited stays.
- `.github/hooks/headwater.json` loses the hook entries of the step in the same way, which occurs under `claude-code` and under `codex`. The step removes the file when nothing but `version` is left in it. The agent under `.github/agents/` is a left-out copy under those two selections, and the first three items apply to it. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- `.mcp.json` stays, and the step names it when it holds a `headwater` server. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- A left-out JSON file that the step cannot read as a JSON object stays as it is. It can still hold an entry of the step when it has the word `headwater`, or the text of an earlier hook entry. The step then names it and gives the reason. A left-out JSON file that the step cannot open stays too. The step names it and gives the reason, because it cannot tell what the file holds. Neither state changes the exit status, except where [the rules for the hook scripts of an earlier release](#the-hook-scripts-of-an-earlier-release) stop the step. A run that stops before it writes prints no line for a left-out copy.

**Under `copilot-cli`, a settings file that `.mcp.json` shares can hold each hook a second time.** An earlier run for `claude-code` put the hook entries there, and the third item keeps them. The Copilot CLI reads the settings file and `.github/hooks/headwater.json`, so it finds each hook in two files. The remedy depends on which path is the link: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

- Where `.mcp.json` is the link, delete the link and run the step again. The step writes a real `.mcp.json`, and it takes its hook entries out of the settings file. The `headwater` server stays in the settings file, so delete it there by hand. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->
- Where `.claude/settings.json` is the link, delete the link. The hook entries stay in `.mcp.json`, and no run of the step takes them out, so delete them there by hand. Your own settings are in `.mcp.json` too, so move them to a real settings file. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

**With no selection, the step removes nothing.** So a repository that deletes its `harness: copilot-cli` line keeps the two files under `.github/`. The step then writes the 11 files of no selection, and `--check` does not read the two files.

A copy that stays does not change the exit status. `--check` removes nothing. It prints one line for each left-out copy that the step names. It exits 0 when the selected files are right and it passes [the rules for the hook scripts of an earlier release](#the-hook-scripts-of-an-earlier-release).

**A left-out copy does not fail `--check`, because `--check` holds the files of the selection.** A left-out copy is not one of those files. Some of these copies also stay after each run, such as an edited file or a `.mcp.json` that holds the server. If such a copy failed the check, a lint job would fail until somebody changed the file by hand. A run can remove other copies, or take hook entries out of them. The line of the check for such a copy names `headwater init --harness`. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter -->

### The policy file of the adopter

A repository can name one file that states its own policy for a change that departs from a governing document ([#2612](https://github.com/headwater-ai/headwater/issues/2612)). The name is one top-level line of `.headwater/taxonomy.yml`:

    harness_policy: docs/agent-policy.md

The value is the path of the file from the repository root, with `/` between its parts. `init --harness` and `init --harness --check` both read the line, and no other verb reads it. [HW-DR-0188](../decisions/0188-the-consumer-declaration-names-one-policy-file-and-the-harness-step-writes-its-path-and-never-opens-it.md) records the decision.

**The step writes the path into the `headwater-orient` skill.** Each copy of that skill then holds one added paragraph in two places. The first is in the section "Before you change a file". It follows the paragraph that says what a session owes when a change departs from a document. The second is at the end of the section "Before your final answer". The paragraph gives the path in a code span. It tells the session to read that file before it decides what a departure from a governing document owes. No other byte of the skill changes, and no other file of the set changes. The digest of the record line is the digest of the text with the paragraphs.

**The engine reads the path and never opens the file.** It does not read the content, and it does not test that the file exists. So an edit of the policy file changes no file of the set, and `--check` stays clean after it. A declaration that names a missing file also passes `--check`. A session that finds no file at the path is the only report of that.

**The policy file can hold the sentences that say when to load a skill of the adopter.** One measurement did not show that they add a load. The engine never opens the file, so those sentences change no file of the set, and `--check` stays clean. The measurement of 2026-12-24 ran 60 sessions, 20 for each of three places ([#2691](https://github.com/headwater-ai/headwater/issues/2691)). With the sentences in the policy file, the session loaded the skill of its prompt in 17 of 20 sessions. With the sentences in `AGENTS.md`, the count was 19 of 20. With no such sentence in any file, the count was 19 of 20. So in this measurement the description of the skill loaded it, and neither file added a load that 20 sessions for each place can show. The sessions opened the policy file in 9, 11 and 10 of 20, in the same sequence. The paragraph that the step writes sends a session to that file when a change departs from a governing document. It does not send the session there at the start. So the policy file is a place for the sentences, and it is not the cause of a load.

**That measurement has four limits.** It ran one version of one tool, Copilot CLI 1.0.129, and the tool chose the model `gpt-6-luna` for each of the 60 sessions. The repository was new and synthetic, and each of its two skills had a narrow description. Nobody measured a skill with a broad description, or a skill among many other skills. 20 sessions for each place can tell a skill that loads almost always from a skill that loads in half of the sessions. They cannot show that two rates are equal. The tool read each tree as not trusted, so no hook and no MCP server of the harness ran. Before you delete an instruction file that only says when to load a skill, run sessions on your own skills. Then read each transcript for a call of the `skill` tool with the name of that skill.

**`--check` holds the reference.** With the line, a copy of the skill without the paragraph fails `--check`, which names the path of the copy. One such copy is a copy that the step wrote before the declaration had the line. `headwater init --harness` writes the paragraph into it. The other is a copy from which somebody removed the paragraph. That copy is an edited file, and the step refuses it as it refuses every edited file of the set.

**A changed line is not an edit of the skill.** A copy that the step wrote for another value of the line, or for no line, has a record line that agrees with its bytes. So after the line changes or goes, `--check` names the copy, and `headwater init --harness` writes the correct text over it. Without the line, each file holds the same bytes as in a repository that never had the line.

**A value that the step cannot read is refused, and never read as no policy.** The step refuses an empty value, a value of spaces alone, a list, a mapping, an absolute path and a path with a `..` part. It also refuses a value with a backtick, a line break or another control character. An absolute path starts with `/` or `\`, or with a drive letter and `:`. The message names the key, says what it holds and says what it takes. The run then writes nothing and exits 1. The line selects nothing of the taxonomy, so it makes no lock stale, and [`headwater check`](headwater-check.md) does not read it.

**The step also refuses three values that cannot be a file under the root** ([#2661](https://github.com/headwater-ai/headwater/issues/2661)). The first is a path under a home folder. The value is `~`, or its first part starts with `~` and another part follows it, as in `~/policy.md` and `~user/policy.md`. A value of one part that starts with `~`, such as `~draft.md`, is the name of a file and passes. The second is a URL. The value starts with a scheme and `://`, as in `https://example.com/policy.md` and `file:///etc/policy.md`. The third is a folder. The last part of the value is empty or is `.`, as in `docs/`, `./` and `.`.

**Two more values are refused, because a tool can read each one as another path** ([#2683](https://github.com/headwater-ai/headwater/issues/2683)). The first is a value with a space in front or behind, as in `" ~/policy.md"` and `"docs/policy.md "`. The step does not remove the space, because the result is a path that the author did not write. YAML drops the spaces around a value on one line with no quotes, so those spaces refuse nothing. The second is a path that a shell variable opens. Its first part starts with `$` and another part follows it, as in `$HOME/policy.md` and `${HOME}/policy.md`. A value of one part that starts with `$`, such as `$draft.md`, is the name of a file and passes. A later part that starts with `$` passes too, as in `docs/$draft/policy.md`.

**The `%NAME%` variable of Windows is refused with the same message** ([#2758](https://github.com/headwater-ai/headwater/issues/2758)). The value starts with `%`, then one or more characters of a name, and then a second `%`, as in `'%USERPROFILE%\policy.md'`. Here a value of one part is refused too, as in `'%USERPROFILE%'`, because the second `%` closes the name. A file name that starts with `$` has no such mark. A value with no closed name in front passes, such as `'%draft.md'` and `100%/policy.md`. A later part passes, as in `docs/%NAME%/policy.md`. The step applies this test on every platform and reads no variable.

**Each test reads the text of the value and never the disk.** So the value `docs` passes where `docs` is a folder, as a path with no file passes. The paragraph on the file above states that limit. A session that finds no file at the path is the only report of it.

**The tests follow no link.** So a path that passes can lead through a symlink to a file outside the repository, and the step does not report it.

**`--for` keeps the line, and the plugin holds no reference.** `--for <tool>` adds its `harness` line and keeps every other byte of the declaration, and the selected copy of the skill holds the paragraph. [The agent plugin](#the-agent-plugin) is one text for every repository, so `--plugin` writes the skill without the paragraph.

### The source of the engine

A repository can state where its engine comes from ([#2613](https://github.com/headwater-ai/headwater/issues/2613)). The statement is one top-level line of `.headwater/taxonomy.yml`:

    engine_source: "https://git.example.org/platform/headwater, tag pinned-0.17"

A hook entry that finds no engine prints the value in place of the address of the public repository. [`headwater hook`](headwater-hook.md#the-output-with-no-engine) states the three forms of that line, and [HW-DR-0189](../decisions/0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md) records the decision. `init --harness` and `init --harness --check` both read the key, and no other verb reads it.

**The step refuses a value that a hook entry cannot print.** The entry reads the line with `sh` alone, and it puts the value into a JSON string as it is. So the value is on the line of the key. It has at most 200 characters, and each one is a letter or a digit of ASCII, a space, or one of `-_./:@+~#,()=?%&`. The step refuses an empty value, a value of spaces alone, a list, a mapping, a block scalar and a value that the next line continues. It also refuses a value with a quote, a backslash or another character outside the class. A value with no quotes starts with a letter, a digit or one of `/._~(`, and holds no colon before a space. Put each other value in double quotes.

**The step also refuses a declaration that the entry and the loader read in two ways.** The entry has no YAML reader. It reads the first line that starts with `engine_source:` at the first column. The step reads the key with the loader and with the steps of the entry. It refuses the declaration when the two give different text. A key in quotes, a second line of the key, and a line of a quoted scalar that starts with the key are such cases. The message names the key, says what it holds and says what it takes. The run then writes nothing and exits 1.

The key selects nothing of the taxonomy, so it makes no lock stale. It changes no file of the set: the entry reads the declaration when it runs. So [the agent plugin](#the-agent-plugin) prints the value too.

### The agent plugin

An agent plugin is one folder that an agent tool loads in each repository of a person. `--plugin <dir>` writes the harness set into `<dir>` as such a plugin ([#2576](https://github.com/headwater-ai/headwater/issues/2576)). A repository that enables the plugin holds no harness file. Claude Code and the Copilot CLI read the same folder, so the option takes no tool name. A path that is not absolute starts at the current directory.

The step reads and changes nothing outside `<dir>`. It does not bind a repository, and it needs no declaration. Without the option, the harness step does what the sections above say.

| File of the plugin | Path under `<dir>` |
|---|---|
| the manifest | `.claude-plugin/plugin.json` |
| the `headwater-orient` skill | `skills/headwater-orient/SKILL.md` |
| the `headwater-authoring` skill | `skills/headwater-authoring/SKILL.md` |
| the `headwater-taxonomy` skill | `skills/headwater-taxonomy/SKILL.md` |
| the `headwater-sweep` skill | `skills/headwater-sweep/SKILL.md` |
| the `headwater-maintainer` agent | `agents/headwater-maintainer.md` |
| the hook entries | `hooks/hooks.json` |
| the program that reads the pin of a repository | `hooks/engine.awk` |
| the `headwater` MCP server | `.mcp.json` |

The five Markdown files hold the same bytes as the copies of [the harness step](#the-harness-step). Those are the copies of a repository that names no tool and [no policy file](#the-policy-file-of-the-adopter). So the agent there is the copy of Claude Code, with its `effort` line. The manifest states the name `headwater`, and the version of the engine that wrote the folder. Its `metadata.headwater` member holds a digest of each other file and one digest of the manifest.

**The hooks and the server are silent in a repository that does not use Headwater.** Each hook entry looks for `.headwater/taxonomy.yml` in the project. When the file is not there, the entry prints nothing and exits 0. [`headwater hook`](headwater-hook.md#the-entries-of-the-plugin) states the entries. [`headwater mcp`](headwater-mcp.md#environment) then answers with no tool. An engine older than this option ignores the variable, so its server still fails there. A session that starts in a directory below the repository root is in such a project.

**One more hook compares versions.** A plugin moves for each repository of a person at one time, and a repository can ask for an earlier engine. At the start of a session, the plugin compares the engine that its hooks run with the pin of the repository. In a repository that pins no engine, it compares that engine with its own version. It also compares its own version with that pin. When one of them does not fit, it says so in one line and blocks nothing. [The entry](headwater-hook.md#what-the-plugin-says-at-the-start-of-a-session) gives each case. To update the plugin, run `claude plugin marketplace update` and then `claude plugin update headwater` in Claude Code. In the Copilot CLI, run `copilot plugin update headwater`. Each tool installs the plugin that your marketplace holds.

**The hooks and the server run the build that the repository pins.** A person can keep builds side by side in `~/.local/share/headwater/engines`, and the plugin takes one by the keys `engine` and `engine_label` of the declaration. With no such build there, it takes the `headwater` on the `PATH`. [The folder of engine builds](headwater-hook.md#the-folder-of-engine-builds) states the paths, which build wins and how to put one there. The folder of the plugin needs no edit for it.

**The server of the plugin starts through `sh`.** So `sh` is on the `PATH` of the agent tool. On Windows, Git for Windows supplies it, and the directory that holds `sh.exe` must be on that `PATH`. An earlier release called `headwater` itself and needed no `sh` for the server. When the server finds no engine, or `hooks/lib.local.sh` does not load, it writes one line on standard error and exits 1.

**When you edited `.mcp.json` of the plugin by hand, restore that file before you run `--plugin` again.** The plugin finds a build with no such edit. An edited file stops the step, and the step then writes nothing. Restore the file from your version control, or delete it.

#### How a repository enables the plugin

Keep the folder in a repository that holds a marketplace file, `.claude-plugin/marketplace.json`. The step does not write that file. Both tools read it:

    {"name": "<marketplace>", "owner": {"name": "<owner>"}, "plugins": [{"name": "headwater", "source": "./plugins/headwater"}]}

Then commit these two members to `.claude/settings.json` of each repository that uses Headwater: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file the adopter writes to enable the plugin -->

    {"extraKnownMarketplaces": {"<marketplace>": {"source": {"source": "github", "repo": "<owner>/<repository>"}}}, "enabledPlugins": {"headwater@<marketplace>": true}}

- **The Copilot CLI** needs nothing else. In a folder that the person trusts, it loads the plugin from that file, in that repository only. A repository that uses the Copilot CLI alone can commit the two members to `.github/copilot/settings.json` instead. Claude Code does not read that file. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file the adopter writes to enable the plugin -->
- **Claude Code** also needs one step for each person and machine. After the person trusts the folder, the person runs `claude plugin install headwater@<marketplace>`.

Enable the plugin for each repository, and not for a person as a whole. Then no session in another repository starts its server.

**A repository uses the committed files or the plugin.** To move to the plugin, delete the committed files by hand. They are the skills and the agent of [the table](#the-harness-step), the hook entries that the step wrote, and the `headwater` server in `.mcp.json`. When the committed hook entries stay, the hooks of the plugin are silent, so that no hook runs twice. The skills and the agent are then there twice. In a repository that selects `copilot-cli`, the hooks of the plugin are silent under the Copilot CLI alone. Claude Code does not read the hook file of such a repository. So the hooks of the plugin run there, and [one agent tool](#one-agent-tool) states it.

**`init --harness --check` does not call a file absent in a repository that enables the plugin.** Such a repository commits a settings file whose `enabledPlugins` holds the member `headwater` or `headwater@<marketplace>` with the value `true`. No other value enables it.

**The check reads two committed files for that member**: `.claude/settings.json` and `.github/copilot/settings.json`. It does not read `.claude/settings.local.json`, `.github/copilot/settings.local.json` or the settings of a person. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the files that say whether a repository enables the plugin -->

**The value `true` in one of the two files is enough.** When one file says `true` and the other says `false`, the check takes the plugin as enabled. This is the rule of the check, and it does not say which file wins in an agent tool. A file that is absent or that does not read as JSON enables nothing, and it does not hide the `true` of the other file. The check reads strict JSON, so a file with comments enables nothing. When [the selection](#one-agent-tool) holds `.claude/settings.json` and the check cannot open that file, the check stops and gives the reason, as in each other repository. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the files that say whether a repository enables the plugin -->

In a repository that enables the plugin:

- **It exits 0 when each committed copy is right, and when there is none.** Standard output says how many files are absent or hold no entry of the step, and that the check does not judge them. Then comes the line "the repository enables the plugin `headwater` in .claude/settings.json. This check cannot see an installed plugin: `headwater init --harness --check --plugin <dir>` checks the folder that you keep". That line names the file that enables the plugin. When both files enable it, the line names `.claude/settings.json and .github/copilot/settings.json`. When the full set is there, the line of a full set comes before that line. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the text that the check prints -->
- **It says when Claude Code does not read the file that enables the plugin.** When `.github/copilot/settings.json` alone enables the plugin, one more line comes last on standard output. The line is "Claude Code does not read .github/copilot/settings.json: to enable the plugin there too, add the same member to .claude/settings.json". The line does not change the exit status. In a repository that selects `copilot-cli`, the check does not print it. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the text that the check prints -->
- **It exits 1 when a committed copy is wrong, or a hook script of an earlier release is there.** Standard error names each one. It then says to delete the committed copies by hand, because a repository uses the committed files or the plugin. A JSON file is a copy when it holds something that the step wrote, or when it does not read as JSON. So a settings file that enables the plugin and holds no hook entry of the step is no copy.
- **It names a copy that [the selection](#one-agent-tool) leaves out, and that copy does not change the exit status.** For a copy that the step wrote and nobody edited, the line says to delete it by hand. For each other copy, the line says why the step keeps it. No line says to run `headwater init --harness`, because that run writes the whole set beside the plugin.

**A repository that selects `codex` is the exception.** Codex does not read the plugin, so that repository needs its committed files. The check then names each absent file and exits 1, as in a repository with no plugin.

#### How the step writes the folder

The step decides each path before it writes or deletes one:

- When a path holds no file, the step writes the file.
- When a path holds the bytes of this release, the step does not write it. So a second run writes nothing.
- When another engine wrote the folder and nobody edited it, the step writes this release over it. It deletes each file that the manifest of the earlier set records and that this release does not have.
- When somebody edited a file of the set, the step names the file, writes and deletes nothing, and exits 1. It does the same when the manifest names another plugin.
- The step never writes or deletes through a symbolic link below `<dir>`. It names the link and exits 1.

The step reads each `\r\n` as `\n`, as [the harness step](#the-harness-step) does. It keeps each other file of the folder, such as a README or a copy of a skill that the manifest does not record, and names it. A `hooks/lib.local.sh` that you add to the folder [extends the hooks](headwater-hook.md#the-entries-of-the-plugin).

**`--check --plugin <dir>` writes nothing.** It exits 0 when the folder holds the set of this engine. It exits 1 for each of these cases except the last, with one message for each:

| What the folder holds | What `--check` says |
|---|---|
| A file of the set is absent | names the file |
| A file of the set was edited | names the file |
| The set of another engine | names the two versions one time, and not each file |
| An edited file of an earlier set that this set does not have | names the file |
| Any other file | names the file, and does not fail |

## Preconditions

Without `--git` or `--harness`, the repository must not already contain `.headwater/taxonomy.yml`. Without `--corpus`, a top-level directory that the command may propose must contain Markdown. Under `--plugin`, neither condition applies. A directory that the command skips, such as `node_modules`, does not count. The selected package may be absent. The command then prints the `vendor` step that installs it, and the steps after it.

## Options

| Option | What it does |
|---|---|
| `--corpus <dir>` | Names the corpus root instead of using tree evidence. |
| `--package <name>` | Names the package to consume. |
| `--git` | Appends the `-merge` lines and the `.headwater/** eol=lf` line to `.gitattributes`. Prints the two `git config` lines that name the driver and the override lines that select it. Appends each line that [`.headwater/.gitignore`](#the-files-that-git-ignores) is owed. On a bound repository, it does this and nothing else. |
| `--git-config` | Also runs the two `git config` lines in this clone, and then appends the override lines to its `info/attributes`. It requires `--git`. |
| `--harness` | With `--plugin`, writes [the plugin folder](#the-agent-plugin) and nothing else. Without it, writes the skills, the agent and the JSON entries of the harness step, at each path that the recorded selection holds. Removes each unedited hook script of an earlier release. With no selection, that is each path of its table that a selection other than `copilot-cli` holds. On a bound repository, it does this and nothing else, or this after the git step under `--git`. |
| `--for <tool>` | Selects one agent tool: `claude-code`, `copilot-cli` or `codex`. Adds the line `harness: <tool>` to `.headwater/taxonomy.yml`, and writes only the files of that tool. Removes each unedited skill, agent file and hook entry that the selection leaves out. It requires `--harness` and is refused with `--check`. |
| `--check` | Writes no file of the harness step, and exits 1 when a path that the selection holds does not hold the bytes of this release, or when a hook script of an earlier release is there. In a repository that enables [the agent plugin](#the-agent-plugin), an absent path is no finding, unless the selection is `codex`. It requires `--harness`. |
| `--plugin <dir>` | Writes the harness set into `<dir>` as [an agent plugin](#the-agent-plugin), and does nothing else. With `--check`, it compares the folder with this release and writes nothing. It requires `--harness`. It is refused with `--for`, `--git`, `--corpus` and `--package`. |
| `--root <path>` | Selects the repository to initialize. Under `--plugin`, it does nothing. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that the declaration and overlay were written, and that `.headwater/.gitignore` holds each line that it is owed. It also means that each step a flag asked for completed: the git step under `--git`, and the harness step under `--harness`. Under `--check`, it means that every path that the selection holds has the bytes of this release, and that no hook script of an earlier release is there. In a repository that enables [the agent plugin](#the-agent-plugin), it means that each copy of a selected path that is there has those bytes. A lock that is for another selection does not change the exit status of `--check`. Under `--plugin`, it means that the folder holds the set of this release.

**1** means one of twelve failures. Under `--plugin`, the step refused the folder or could not write it. With `--check`, the folder is not the set of this release. The repository is already bound and neither `--git` nor `--harness` is present. A path that the selection holds has a file that the step did not write, and then the step writes no file of the set. A hook script of an earlier release was edited, or another hook still uses one, and then the step writes and removes nothing. Under `--check`, a path that the selection holds does not have the bytes of this release, or such a script is there. An absent path is no such failure in a repository that enables the plugin and does not select `codex`. The `harness` line of the declaration does not hold one of the three names, the `harness_policy` line does not hold one path of a file under the repository root, the `engine_source` line does not hold one line of text that a hook entry can print, or the declaration does not load. Nothing is written then. `--for` names another tool than that line, or the line cannot be added at the end of the declaration. Nothing is written then. No corpus root could be proposed. A file could not be read or written. The step refuses a selected path that cannot be read, and a path that fails [the test of each write](#the-harness-step). It then writes no file. A left-out copy that cannot be read is a failure only where [the rules for the hook scripts of an earlier release](#the-hook-scripts-of-an-earlier-release) stop the step. A `git config` line failed, and then no override is written. Or `--git` ran inside a git repository and git did not give the merge attributes. Git can also fail to say whether a line sets `eol` under `.headwater/`. Or [the ignore step](#the-files-that-git-ignores) could not tell which lines are owed, or could not write them. The step then does its other work, prints the reason on standard error, and exits 1, as [`headwater derived`](headwater-derived.md) does.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads no environment variable. When it binds a repository, and under `--git`, it runs `git` from the `PATH` for `git rev-parse`, `git ls-files` and `git check-ignore`. Under `--git`, it also runs `git` for `git check-attr`, `git rev-parse` and `git config --get`. Under `--git-config`, it also runs `git config` to write the two lines.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.yml` | Written as the consumer declaration, with the `engine` range of the engine that ran the verb. When the verb binds the repository and under `--git`, read for the `descriptor` block. Under `--harness`, read for the `harness` line, which `--for` adds, for the `harness_policy` line, and for the `engine_source` line. A hook entry with no engine reads the `engine_source` line too. |
| `.headwater/overlay.yml` | Written with interview prompts. |
| `.headwater/taxonomy.lock` | Under `--harness`, read for the agent tool that it records. A lock that is absent or does not read gives no line and no error. |
| `.headwater/.gitignore` | Read, and appended to with [each line that is owed](#the-files-that-git-ignores), when the verb binds the repository and under `--git`. |
| `.gitignore` at the root | Read by hand outside a git repository. Inside one, git reads each `.gitignore` that applies. Never written. |
| Repository directories | Read to propose the corpus root and package location. Under `--git`, read to find each file that carries the generated-file marker. |
| `.gitattributes` | Under `--git`, read, and appended to with one line for each derived file that it does not declare. It also gets `.headwater/** eol=lf` where no line sets `eol` under `.headwater/`. |
| `.git/config` | Under `--git-config`, written by the two `git config` lines. |
| `info/attributes` in the git directory | Under `--git-config`, read, and appended to with one `merge=headwater-regenerate` line for each derived file that it does not select. Git names the path. Without `--git-config`, not written. |
| `.claude/skills/headwater-*/SKILL.md`, `.agents/skills/headwater-*/SKILL.md`, `.claude/agents/headwater-maintainer.md`, `.github/agents/headwater-maintainer.agent.md`, `.claude/settings.json`, `.github/hooks/headwater.json` and `.mcp.json` | Under `--harness`, read, and written where [the harness step](#the-harness-step) permits. A skill, an agent file or a hook entry that [the selection](#one-agent-tool) leaves out can be removed. Under `--check`, read and not written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=paths headwater init --harness writes into the repository of the adopter --> |
| `.github/copilot/settings.json` | Under `--harness --check`, read for the member that [enables the plugin](#how-a-repository-enables-the-plugin). Never written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file that says whether a repository enables the plugin --> |
| the six hook scripts of an earlier release under `.claude/hooks/` | Under `--harness`, read, and removed where [the step wrote them](#the-hook-scripts-of-an-earlier-release). Under `--check`, read. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter --> |
| `.claude/hooks/lib.local.sh` | Under `--harness` with the `copilot-cli` selection, looked for and named in one line, as [one agent tool](#one-agent-tool) states. Never read and never written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a file the adopter writes to extend the hooks --> |
| the nine files of [the plugin](#the-agent-plugin) under `<dir>` | Under `--plugin`, read, written and deleted as that section permits. Each other file there is read and not changed. Under `--check`, all are read. |
| `.claude/settings.local.json`, `.codex/hooks.json`, each other `.github/hooks/*.json` and each other script in `.claude/hooks/` | Under `--harness`, read only where the step would remove a hook script. Never written. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=files an earlier release wrote into the repository of the adopter --> |

## See also

[`headwater hook`](headwater-hook.md) is the verb that the hook entries call. [`headwater taxonomy resolve`](headwater-taxonomy.md) validates the declaration and writes the lock. [`headwater infer`](headwater-infer.md) reports the first adoption debt.
