---
id: HW-DR-0077
status: current
status_since: 2026-09-20
summary: "An adopter needs the binary, a data-only package, Git, `sh`, `curl`, `tar`, eight POSIX utilities, the four APT programs and, on Windows, five PowerShell cmdlets, and nothing else. Every other program reaches Headwater through a verb that the binary configures on request, and no adopter-facing page instructs this repository's own tooling."
last_verified: 2026-12-25
title: "77 — The consumer surface is what an adopter receives, runs and must have installed, and it is a closed and declared list"
relations:
  constrains:
    - HW-DR-0072
    - HW-DR-0049
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-fable-5-1
  activity: measure+draft
  accepted_by: j.baxter
  evidence_basis: evidenced
---

# 77 — The consumer surface is what an adopter receives, runs and must have installed, and it is a closed and declared list

## Context

[HW-DR-0072](0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) rules on what an adopter runs for the governed loop. The loop is what reads the corpus, checks it, writes it and resolves its taxonomy. That record is silent on everything else an adopter meets. It does not cover installation, CI, the agent harness or site publication. It does not say what an adopter receives or what an adopter must have installed. Its last paragraph keeps `tools/` and `.githooks/` exactly as they are, so it draws no line in the tree.

An audit of the tree on 2026-09-20 measured what that silence costs. [#892](https://github.com/headwater-ai/headwater/issues/892) holds the full inventory, and five of its findings carry this ruling.

**The first prerequisite of the tutorial is a Rust toolchain.** [The tutorial](../tutorials/your-first-governed-corpus.md) lists Rust 1.91 and `curl` before step 1. The README and the hand-built site lead with `cargo install`. The one archive with no toolchain runs on x86_64 Linux with a recent glibc and on nothing else.

**The one check of the boundary allows the toolchain.** `.claude/tutorial/adopter_interface.py` reads the fenced command blocks of `README.md` and the tutorial. Its allow list passes `cargo install` and `cargo build`. It reads no verb contract, no how-to guide, no site page and no text of the shipped package.

**Documents for an adopter name scripts that only this repository has.** Six verb contracts under [the command surface](../interfaces/README.md) name one, and `.githooks/change-manifest` and `tools/site/refresh-figures.sh` are two of them. The shipped `conformance.yml` instructs `git config core.hooksPath .githooks`, and nothing gives an adopter that directory. `tools/README.md` says that nothing in `tools/` ships to an adopter, and two scripts beside it address one.

**The merge hazard ships and the protection does not.** `headwater generate` writes folds over the whole corpus into every adopter's tree. [HW-DR-0049](0049-a-corpus-wide-fold-is-derived-and-never-stored.md) names the hazard and says that an adopter inherits the rule rather than the artifacts. The hooks that protect this repository resolve an engine under `engine/target`, which no adopter has. Each `python3` call in them guards a check of this repository's own site and fails open. The general half of the merged-state check is already two verbs, `headwater generate --check` and `headwater taxonomy resolve --check`.

**Two specification parts promise what no release carries.** [The vision and scope](../spec/vision-and-scope.md) says that the skills and the hooks ship with the first release. [AI integration](../spec/ai-integration.md) calls that machinery the adoption model. The release archive holds a binary and a license, and the package holds no harness file.

The owner's statement for release 0.2 is that an adopter needs nothing but the `headwater` binary. No Rust toolchain, no Python and no script of this repository is part of it. The owner ruled on ten questions from the audit on 2026-09-20, and the comment of that date on #892 records each answer. This record is where those rulings live.

## Decision

**The consumer surface is everything that an adopter receives, is told to run, or must have installed.** It is a closed list and a declaration holds it. A thing that is not on the list is not the adopter's, and no page for an adopter instructs it.

**Four populations make the whole tree, and every file belongs to exactly one.**

1. **Mandatory.** The `headwater` binary and a taxonomy package that holds data and no executable file. The platform prerequisites are Git, `sh`, and `curl` and `tar` as the download and unpack tools of the operating system. Eight POSIX utilities and `sh` builtins are also platform prerequisites, and a page for an adopter may assume each one. They are `cd`, `echo`, `grep`, `mkdir`, `printf`, `rm`, `wc` and `xargs`. On Debian and Ubuntu, the APT route also uses the package manager of the operating system. Its programs are `apt-get`, `sudo`, `install` and `tee`, and one `curl` of `https://headwater.tools/apt/headwater-archive-keyring.asc`. On Windows, the install route uses PowerShell. Its cmdlets are `New-Item`, `Invoke-WebRequest`, `Get-FileHash`, `Get-Content` and `Expand-Archive`. These prerequisites are not this project's, and the surface declares each one by name. The surface also declares `headwater` as a command, and it is not a prerequisite, because it is the mandatory binary of this population. No Rust toolchain, no Python and no script of this repository is mandatory.
2. **A declared integration point.** Another program calls Headwater here. The five points are git, a CI forge, an agent harness, a shell and a site generator. At each point the executable that the other program calls is a `headwater` verb. The binary writes or prints the configuration, and the explicit command of the adopter is the consent. Each point declares its dependencies beyond the binary.
3. **A companion.** A tool that an adopter may run and that no conformance level requires. The citation checker, the probe recorder and the model fetch are companions. `headwater probe`, `headwater neighbors` and `headwater sweep` sit outside the bar of 0.2 with their helper scripts. A companion states its dependencies and lives outside `tools/`.
4. **Local to this repository.** `tools/`, `.githooks/`, `.claude/`, `.github/`, `site/` and `mkdocs/`. No page for an adopter instructs a file of this population. Such a page may cite one as the way this repository does a thing, in a passage that says so.

**The test for a new case is the question of who holds the file.** A file that an adopter must hold belongs to population 1 or 2. It is the binary, data, or a line that the binary wrote. A file that only this repository holds belongs to population 4. The necessity test of HW-DR-0072 still decides whether an integration point is legal at all.

**Merge safety ships as verbs and as configuration that `headwater init` writes.** A verb of the binary is the merge driver. It keeps the current side of a derived fold, exits non-zero and names the producer command. `headwater generate --check` and `headwater taxonomy resolve --check` hold the merged state. On request, `headwater init` writes the `.gitattributes` lines and the shims that git needs. A shim is one line of `sh` that calls a verb, because git already requires `sh`. No script body ships. The half of `.githooks/` that protects the hand-built pages of this repository never ships.

**The binary prints the `git config` lines by default and runs them only under an explicit flag.** Git takes no executable from a repository without the consent of the clone, and a printed line keeps that consent with the adopter.

**A merge-driver verb does not break the rule of [AI integration](../spec/ai-integration.md) about hooks.** That rule forbids a second answer to a question that `route` or `check` answers. The driver answers a question that no verb answers, which is what a merge does with a derived fold.

**The binary emits the skills and the harness hooks, and a hook configuration calls verbs only.** [HW-DR-0055](0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md) already requires the second half. [`headwater init --harness`](../interfaces/headwater-init.md#the-harness-step) writes the skills and the maintainer agent, and the first release after 0.5.0 carries it. Since [#1871](https://github.com/headwater-ai/headwater/issues/1871), the same step also writes the hooks and the MCP server entry. The amendment of 2026-12-23 states the form of the hooks: entries that call `headwater hook`.

**The supported platforms of 0.2 are a static Linux x86_64 build and a macOS arm64 build at the least.** `cargo install` is a labeled alternative and never the lead route.

**Site publication through a static-site generator is a declared integration point and is outside the mandatory surface.** MkDocs needs Python, and that dependency belongs to the generator. Headwater builds no renderer, as [the vision and scope](../spec/vision-and-scope.md) states.

**`tools/headwater-bootstrap.sh` leaves the surface when `headwater taxonomy vendor` takes a location.** [HW-DR-0075](0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) rules that verb. A stub stays at the published URL for one release and names the verb to run.

## Consequences

**HW-DR-0072 stands, and this record narrows its last paragraph.** It remains the rule for the governed loop and for the necessity test. `tools/` and `.githooks/` stay as producers that no adopter sees, and population 4 is the name for them. What changes is that a page for an adopter may not instruct them. The sentence of its Consequences that calls the bootstrap fetch the one declared exception is stale against its own Decision, and [#959](https://github.com/headwater-ai/headwater/issues/959) corrects it.

**HW-DR-0072 is accepted and rests on HW-DR-0075, which is a draft.** #959 does not build until HW-DR-0075 is accepted. (Note of 2027-01-02: HW-DR-0075 is accepted and #959 landed. HW-DR-0072 is `asserted` again, because an agent added the second entry of its list.)

**The sentence of HW-DR-0049 about an adopter did not describe what ships.** An adopter inherits the rule and also the verbs that hold it. [#574](https://github.com/headwater-ai/headwater/issues/574) accepted HW-DR-0049 on 2026-09-23 and rewrote that sentence to say so.

**[The vision and scope](../spec/vision-and-scope.md) and [AI integration](../spec/ai-integration.md) stated a delivery that no release made.** [The vision and scope](../spec/vision-and-scope.md) said that release 0.1 carries the skills and the hooks, and no release carried them. [#1586](https://github.com/headwater-ai/headwater/pull/1586) closed the gap for the skills, and [the vision and scope](../spec/vision-and-scope.md) now says that `headwater init --harness` writes them. [HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md) holds the gap for the hooks.

**Nothing checks this record.** The population of a file is stated here and in no declaration. [#976](https://github.com/headwater-ai/headwater/issues/976) declares the surface as a manifest, generates a page under `docs/interfaces/` from it, and reads every page for an adopter against it. [#933](https://github.com/headwater-ai/headwater/issues/933) rejected a wide rule because a list of one entry reports zero by construction. That reason does not hold here, because the audit counted at least 12 live findings under `docs/interfaces/` alone.

**Four issues carry the build.**

- [#974](https://github.com/headwater-ai/headwater/issues/974) makes the merge driver a verb, and `headwater init` writes the git configuration on request.
- [#975](https://github.com/headwater-ai/headwater/issues/975) attaches the two static archives to every release and leads every page with the download.
- #976 declares the surface and holds the pages for an adopter against it.
- #959 removes the bootstrap script from the tutorial, the README, the site and the release notes.

[#833](https://github.com/headwater-ai/headwater/issues/833) packages the CI integration point, and its action downloads a release archive and never runs `cargo`. [#977](https://github.com/headwater-ai/headwater/issues/977) and [#978](https://github.com/headwater-ai/headwater/issues/978) carry the site generator point in release 0.6.

**One directory holds what the binary cannot carry.** A CI action and a generator configuration are files that an adopter copies, and the binary cannot be either. They live together in one directory outside `tools/`. The location of a file then answers which population it belongs to. #833 names that directory when it lands the first file.

**Amended 2026-09-24: population 1 names the POSIX utilities that the pages for an adopter use.** The first text named Git, `sh` and the download and unpack tools. The tutorial and the relocation how-to also tell an adopter to run eight POSIX utilities. The owner ruled at the fifth merge of run 20260924-0411 to widen the clause by name and not to rewrite the pages. [#1051](https://github.com/headwater-ai/headwater/issues/1051) raised the ruling, and [#1070](https://github.com/headwater-ai/headwater/issues/1070) carries the amendment. The record is not superseded, and the other clauses do not change.

**Amended 2026-09-29: population 1 names the programs of the APT route.** The README tells an adopter on Debian or Ubuntu to install the `headwater` package through `apt`. That block runs `apt-get`, `sudo`, `install` and `tee`, and it runs `curl` for the keyring and not for a release archive. The owner ruled in run 20260928-1109 to allow the whole block and to widen the clause by name. [#1230](https://github.com/headwater-ai/headwater/issues/1230) raised the ruling and carries the amendment. `surface.commands` in `.headwater/overlay.yml` names the four programs. `.claude/tutorial/adopter_interface.py` admits each one only in the shape that the block runs. The record is not superseded, and the other clauses do not change.

**Amended 2026-10-01: population 1 names the install script and `uname`.** The site tells an adopter to run `curl -fsSL https://headwater.tools/install.sh | sh`. That script runs `uname` to find the archive for the machine, and `curl` and `tar` to fetch and unpack it. It uses `sha256sum` or `shasum` to check the archive when either is present, so neither is a prerequisite. The site serves `site/install.sh` byte for byte at that URL, as it serves the APT keyring. The owner asked for the script in [#1545](https://github.com/headwater-ai/headwater/pull/1545), which carries the ruling and this amendment. `surface.commands` in `.headwater/overlay.yml` names `uname`, the record is not superseded, and the other clauses do not change.

**Amended 2026-10-03: a release carries the skills and the maintainer agent, and the hooks wait on #1648.** The first text kept the skills and the hooks out of release 0.2 and named release 0.3 as the first to carry them. Since [#1586](https://github.com/headwater-ai/headwater/pull/1586), `headwater init --harness` writes the skills and the maintainer agent, and no tag carries that verb yet. The owner ruled on [#1578](https://github.com/headwater-ai/headwater/issues/1578) to correct this record there ("Add to #1578"). The owner also ruled that one `headwater hook` verb delivers the hooks in a later milestone, and [#1648](https://github.com/headwater-ai/headwater/issues/1648) carries it. So no script body ships, and the vehicle clause does not change. The record is not superseded, and the other clauses do not change.

**Amended 2026-10-29: `headwater init --harness` writes the hooks as `sh` scripts, and the `headwater hook` verb does not come first.** The owner ruled on 2026-10-28 and 2026-10-29, in the body of epic [#1868](https://github.com/headwater-ai/headwater/issues/1868), that `headwater init` ships the hooks layer and the MCP server. [HW-DR-0112](0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) measures that layer, and [HW-PD-0026](../process/decisions/0026-we-pivot-rather-than-carry-debt-forward.md) prefers a pivot to a debt that waits. That ruling is later than the ruling of 2026-10-03 on #1578, and it is specific, so it replaces that ruling for the hooks. [#1871](https://github.com/headwater-ai/headwater/issues/1871) carries the change. Three clauses follow from it.

- The step writes six `sh` scripts under `.claude/hooks/`, the hook entries in `.claude/settings.json` that call them, and a `headwater` server in `.mcp.json`. The binary carries the text of each file, so a release and its hooks are one thing. The clause "No script body ships" stays true of the git integration point, where a shim is one line.
- Each script calls only `headwater` verbs and the prerequisites of the agent harness point. That point declares `git`, `awk`, `sed` and `cat` in addition to the platform prerequisites of population 1. A page for an adopter still does not instruct the last three, so `surface.commands` does not change.
- [#1648](https://github.com/headwater-ai/headwater/issues/1648) can still replace the scripts with one `headwater hook` verb, but a hook does not wait on it. The configuration for Copilot and Codex is still owed, and [HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md) holds it.

The record is not superseded, and the other clauses do not change.

**Amended 2026-12-03: population 1 names PowerShell and five cmdlets for the Windows route.** Release v0.8.6 carries a Windows zip, and a Windows adopter has no `curl` pipe to `sh` and no `tar` route to the zip. So the README and the install page give a PowerShell block. It runs `New-Item` to make the directory, `Invoke-WebRequest` to download the zip and its `.sha256` file, and `Get-Content` and `Get-FileHash -Algorithm SHA256` to compare the two. It runs `Expand-Archive` only when they agree. PowerShell comes with Windows 10 and 11, so it is a prerequisite of the operating system and not of this project. The owner ruled on [#1601](https://github.com/headwater-ai/headwater/issues/1601#issuecomment-7334998750) on 2026-12-02: "1601 - do tag/push/release as necessary". The sequence of that comment names "amending HW-DR-0077 if it needs to", so this amendment takes that ruling and asks no second one. `surface.commands` in `.headwater/overlay.yml` names the five cmdlets. `surface.command.undeclared` reads no `powershell` fence, so `.claude/tutorial/adopter_interface.py` holds the README block to the five cmdlets and to a release URL. The steps of the tutorial stay POSIX shell commands, and on Windows a reader runs them in the `sh` that Git for Windows installs. The record is not superseded, and the other clauses do not change.

**Amended 2026-12-23: one `headwater hook` verb replaces the six scripts, and the step removes the scripts that it wrote.** The owner ruled on [#1648](https://github.com/headwater-ai/headwater/issues/1648) on 2026-10-03: "Add a hook command", and "Add a removal step then". The amendment of 2026-10-29 changed only which came first, and the scripts have shipped since. Three clauses follow, and they replace the first and the third clause of that amendment.

- `headwater hook <moment>` answers the five moments, and the entries in `.claude/settings.json` call it. [AI integration](../spec/ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind) refused such a verb because two entry points to one answer drift apart. The verb keeps that reason: it has no answer of its own, and each fact comes from `route`, `explain`, `derived`, `check` or `json`. So the clause "No script body ships" is true again of every integration point.
- `headwater init --harness` removes each script that an earlier release wrote and nobody edited, after it changes the entries that call them. It refuses where a script is edited or where another hook still uses it.
- The prerequisites of the agent harness point do not change. The verb still runs `sh`, `git`, `awk`, `sed` and `cat`. The Copilot CLI reads the entries in `.claude/settings.json`, so only the configuration for Codex is still owed.

The record is not superseded, and the other clauses do not change.

**Amended 2026-12-25: a repository that selects `copilot-cli` alone gets its hook entries in `.github/hooks/headwater.json`.** [HW-DR-0192](0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md) records the ruling of the owner of 2026-12-24 on [#2692](https://github.com/headwater-ai/headwater/issues/2692). It changes one sentence of the amendment of 2026-12-23: "The Copilot CLI reads the entries in `.claude/settings.json`". That sentence stays true of a repository with no `harness` line and of one that selects `claude-code`. Under `harness: copilot-cli`, the step writes the same entries to `.github/hooks/headwater.json` and the agent to `.github/agents/`, and it writes no file under `.claude/`. The entries still call `headwater hook`, so no script body ships. The record is not superseded, and the other clauses do not change.

**Amended 2026-12-25: the README states the one line of the install script, and the check passes that pipeline and no other pipe into a shell.** Since the amendment of 2026-10-01, the site tells an adopter to run `curl -fsSL https://headwater.tools/install.sh | sh`. The owner ruled on [#2620](https://github.com/headwater-ai/headwater/issues/2620) on 2026-12-24 that the install section of the README may open with the same line. The ruling keeps the steps that download the archive by hand directly below that line, so a reader can still check the archive first. `.claude/tutorial/adopter_interface.py` passes the line only as a whole pipeline of those two pieces. It still refuses each piece alone, and it refuses another host, another shell, an argument, an option and a third piece. The line is not the release download, so `cargo` does not pass after it. `tools/repo/readme-fixtures.sh` holds the line of the README to the line of the install page, and `.github/workflows/install-routes.yml` runs it each day. `sh`, `curl` and `uname` are already in `surface.commands` in `.headwater/overlay.yml`, so that list does not change. The record is not superseded, and the other clauses do not change.

**Amended 2027-01-02: one script body can ship, the opt-in wrapper that fetches the first engine.** The owner ruled on [#3016](https://github.com/headwater-ai/headwater/issues/3016) on 2027-01-02 that a decision record comes first and that `headwater init` then writes `headwaterw` as an opt-in. [HW-DR-0213](0213-a-repository-can-carry-a-wrapper-that-fetches-its-one-pinned-engine-and-the-wrapper-is-written-only-on-request.md) is that record. It gives "No script body ships" its one exception. That clause makes a shim one line that calls a verb, and no verb can run before the first engine is there. The wrapper belongs to population 2, as a sixth integration point. At the other five points, the executable that the other program calls is a `headwater` verb. At this point a person or a CI job runs the script, and the script starts the binary. The binary writes the script only under an explicit option, and no hook runs it. Population 1 does not change. The wrapper also needs `sha256sum` or `shasum` outside Windows, and it can need a program or a cmdlet that places the build. The change that builds the wrapper declares each of these as a dependency of the integration point. No release carries the wrapper yet. The record is not superseded, and the other clauses do not change.

**Whether `headwater neighbors` ships at all is a separate decision.** Its only caller is `.claude/hooks/lib.local.sh`, which is local to this repository. The shipped intent moment does not call it. This record places the verb among the companions and rules nothing more about it.
