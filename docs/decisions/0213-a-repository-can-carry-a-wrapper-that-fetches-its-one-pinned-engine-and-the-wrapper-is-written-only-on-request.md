---
id: HW-DR-0213
status: current
status_since: 2027-01-02
summary: "The ruled form of an opt-in `headwaterw`: a script that downloads one exact engine release, compares it with a SHA-256 in `.headwater/wrapper/engine.pin`, and runs it. Only the first engine meets the necessity test, no build of a fork is fetched, and Windows gets a `.cmd` file. #3016 builds it."
last_verified: 2027-01-02
title: "A repository can carry a wrapper that fetches its one pinned engine, and the wrapper is written only on request"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  constrains:
    - HW-DR-0072
    - HW-DR-0075
    - HW-DR-0077
    - HW-DR-0187
  traces_to:
    - HW-DR-0189
    - HW-DR-0195
    - HW-DR-0209
---

# A repository can carry a wrapper that fetches its one pinned engine, and the wrapper is written only on request

## Context

A person who clones a governed repository needs an engine before the first check. No committed file of a repository fetches one. The person, or the CI job, runs the install script, a package manager or an action first.

[#3016](https://github.com/headwater-ai/headwater/issues/3016) asks for a wrapper in the style of Maven's `mvnw`: a small committed script that fetches one exact release and runs it. The owner ruled on 2027-01-02 to write this record first, and then to let `headwater init` write the wrapper on request.

Three records in force bear on it.

- [HW-DR-0072](0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) permits a point outside the binary only where the binary cannot do the work without the loss of a property. Its list grows by a decision record.
- [HW-DR-0077](0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md) says that no script body ships.
- [HW-DR-0187](0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) says that a third verb that fetches needs a record of its own. The verb that writes the pin reads the release index, so it is that third verb.

Three facts set the form of the answer.

- The `engine` key of `.headwater/taxonomy.yml` is a range, so two runs on two days can give two releases. No key states one release with a digest for each platform.
- The release index listed 41 engine releases on 2027-01-02. 24 of them have an archive and a SHA-256 for each of the five platforms that the pin names.
- Headwater signs no engine archive and publishes no build provenance. GitHub makes each release immutable and signs an attestation that joins the tag to the digest of each archive.

## Decision

**No release carries the wrapper yet. #3016 builds it.** Each statement below is a rule for that build.

### The necessity test, and why this script can ship

**The fetch of the first engine meets the necessity test of HW-DR-0072.** No binary is there to do that work. Without the wrapper, the repository loses one property. With it, on a host with no engine, a fresh clone fetches and runs the exact bytes that the repository reviewed.

The install script does not give that property. The site serves its current text. It selects a release when it runs, unless the person names one. It reads each digest on the day of the install, and no digest comes from the repository. A person who needs only a release that fits uses the install script. Convenience is not the ground of this ruling. The list of HW-DR-0072 gets a second entry and stays closed.

**A script body can ship here, because no verb can do the work.** HW-DR-0077 says that a shim is one line that calls a verb. Before the first engine is there, no verb can answer that line. Four limits bound this one exception.

1. The wrapper fetches, compares, places and starts one program, and does nothing else. It reads no document, no taxonomy and no `engine` range.
2. Its text is the same in every repository for one release. The binary writes the text, and `headwater init --wrapper --check` names a wrapper that somebody edited or that another release wrote.
3. `headwater init` writes it only under the explicit option.
4. No hook, no plugin, no verb and no MCP server runs it. A person or a CI job does.

### Where the exact version and the digests are

**They are in `.headwater/wrapper/engine.pin`, a file that the verb writes and nobody edits.** It holds a format number, one version, and the SHA-256 of the archive for each of five platforms.

```text
# Written by `headwater init --wrapper`. Do not edit.
format 1
version 0.23.0
aarch64-apple-darwin <64 hex digits>
aarch64-unknown-linux-musl <64 hex digits>
x86_64-apple-darwin <64 hex digits>
x86_64-pc-windows-msvc <64 hex digits>
x86_64-unknown-linux-musl <64 hex digits>
```

The values are not in the script. The text of the script would then differ in each repository, and `--check` could not tell an edit from a pin. They are not in `.headwater/taxonomy.yml`. A person writes that file with comments, and a verb must not rewrite it.

**The `engine` range stays the one statement of what the repository accepts, and the pin is one release inside it.** The verb refuses a version that the range does not admit. `--check` fails when a later edit of the range excludes the pin. It also fails on a pin file that does not have the form above. It cannot find a changed digest, because it has no network and nothing to compare. A person finds that in the review, and a run with a changed digest refuses the published archive. The wrapper does not compare the two, because the engine compares itself with the range on each run.

In a repository that states a range, the plugin still selects the highest build in the folder that the range admits. That is the build of the wrapper, unless the person has a higher one that the range admits. A repository that needs one exact engine everywhere writes an exact range, such as `engine: "=0.23.0"`.

### Which verb moves them at an upgrade

**The verb is `headwater init --wrapper`, with an optional `--engine <version>`.** With no `--engine`, the pin is the version of the engine that runs the verb, so the script and the pin come from one release.

The verb reads the five digests from `https://headwater.tools/releases.json`, through `headwater-fetch` and with no credential. This is the record that HW-DR-0187 asks for, and it permits that one read. The boundary of [HW-DR-0075](0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) does not move: one crate has the client, and no check fetches. `--wrapper --check` uses no network.

The verb refuses, and writes nothing, in each of these cases:

- The range does not admit the version.
- The index does not list the version.
- One of the five digests is absent.

An upgrade with the wrapper alone is two commands. The first moves the pin, and the second writes the script of the new release. Between the two, `--check` names the script of the earlier release. When the range excludes the new release, the person edits the range first.

```text
./headwaterw init --wrapper --engine 0.24.0
./headwaterw init --wrapper
```

### A build of a fork

**The wrapper fetches no build of a fork, and no declared address changes that.** The script holds the address `https://github.com/headwater-ai/headwater/releases/download/v<version>/`. No key, no variable and no line of the pin file changes it. In a repository that states `engine_label`, the verb refuses and names `engine_source`, the line of [HW-DR-0189](0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md) that tells a person where the engine comes from. `--check` fails where somebody adds `engine_label` after the wrapper. There are four reasons.

- **A changed pin file can select only a published release of Headwater.** With an address beside the digest, a change of two lines of data could run any program. That program would run on each computer of a developer and on each CI runner. With the fixed address, that change must be in a script that `--check` holds.
- A fork can use the version number of a release. Its build in `versions/<version>/` would then answer for that release in every other repository of the person.
- A label is a name that anybody can choose ([HW-DR-0195](0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md)). Nothing checks that two repositories mean one build by it.
- A host that cannot reach GitHub can put the build in the folder by another route, and the wrapper then needs no network. `curl` also obeys the proxy variables of the person.

### The form on Windows

**Windows gets `headwaterw.cmd` at the root and `.headwater/wrapper/headwaterw.ps1`.** `cmd` and PowerShell 5.1 are the only shells that come with Windows.

- The form is not a `.ps1` file alone, because the default policy of a Windows client refuses to run one.
- The form is not one file that is both. Such a file runs its own text as a string, which is a pattern that virus scanners block.
- PowerShell only fetches the build and prints its path. `cmd` then starts the program with the arguments as the person typed them, because PowerShell 5.1 changes an argument that holds a double quote.
- The `.cmd` file starts the other file with `-NoProfile -ExecutionPolicy Bypass`. A policy that an administrator set still wins. The wrapper then fails and says so, and it does not go around the policy.
- In Git Bash, `./headwaterw` calls the same PowerShell file. So `./headwaterw check` is one command on each system, and no second program reads a zip.
- Only `x86_64` has a Windows archive. The wrapper refuses each other processor.

### What the wrapper does on each system

1. It finds the pin from its own location and not from the current directory. It accepts only the form above, with each line one time and in that order. It ignores a carriage return at the end of a line.
2. It uses the folder of builds of [HW-DR-0209](0209-a-pin-of-the-engine-is-matched-with-the-names-in-one-folder-of-builds-and-is-never-a-path.md), which is `~/.local/share/headwater/engines`. It also obeys the setting that moves the folder, which [#3006](https://github.com/headwater-ai/headwater/issues/3006) adds. It does not search the `PATH`.
3. When `versions/<version>/` holds a build whose `--version` is exactly the pin, it runs that build with no request. It refuses anything else at that path, names the path, changes nothing there and runs nothing.
4. Otherwise it downloads over `https` alone, also after a redirect. It compares the archive with the committed digest before it unpacks anything. It then places the build in the way that [#3014](https://github.com/headwater-ai/headwater/issues/3014) settles for the install script. Two first runs at one time leave one whole build.
5. **With no tool to compute a SHA-256, it runs nothing.** The install script continues there. The wrapper does not, because the digest is the reason that it exists.
6. Each message goes to standard error. The engine gets the arguments, the standard input and the current directory unchanged, and its exit status is the exit status of the wrapper. When the wrapper refuses or fails before it starts the engine, its exit status is never 0. The contract of `headwater init` states the value, and the message says which refusal occurred.

### The line for no engine

**Where a repository carries the wrapper, the line of a hook with no engine says that the repository carries `headwaterw` and what that file does.** It tells nobody to run the file. The plugin loads in each folder that a person opens, and a model reads the line. An order to run a file of a stranger must not come in the voice of Headwater.

The line also does not say that the hooks then work. The hook entries that a repository commits do not read the folder of builds, so the wrapper gives them no engine. It helps the command line, a CI job and the plugin.

### What the digest protects, and what it does not

- **To run `./headwaterw` is to trust the repository**, as with `make`, `mvnw` or an npm script. The digest does not protect a person from the repository that carries it.
- **The digest protects against a change after the pin.** It finds a changed archive, a changed index and a changed network path. GitHub keeps each release immutable, and the digest is a second guard against a changed one.
- **The digest does not protect the day of the pin.** The verb takes it from the index and reads no attestation. A person who reviews the pull request can compare it with the release page, or with the attestation that GitHub signs. The attestation joins the archive to the tag, and it does not say how the archive was built.
- **A build that is already in the folder is trusted by its name and its `--version`.** The digest is the digest of the archive, so the wrapper cannot compare it with the unpacked program. On such a host, the wrapper does not prove that the program is the reviewed one. A program that can write in that folder already runs as the person.
- **A pull request from a stranger can change the script, and CI then runs the changed script.** That is true of each script that CI runs.
- **No text of the pin file reaches `eval`.** None of it becomes a part of a path or an address before the whole file has the strict form.

### What opens this again

- **The ruling on forks:** an adopter that publishes a fork with a release index and cannot use `engine_source`. The new record then needs a folder for each digest and not for each version.
- **The whole ruling:** a forge or git gets a way to fetch a pinned tool with a digest. A first report that an edited wrapper passed a review also opens it.

## Consequences

- HW-DR-0072 has two entries on its list. The second entry is opt-in, so an adopter still needs the binary and nothing else.
- HW-DR-0077 has one exception to "No script body ships". No prerequisite of population 1 changes. A host that runs the wrapper also needs `sha256sum` or `shasum`. The build of #3016 declares those two, and each other program that the wrapper runs beyond population 1, as dependencies of the integration point.
- This record permits the third verb that fetches, after `headwater taxonomy vendor` and `headwater releases`. `headwater init` uses the network under `--wrapper` alone, and not with `--check`.
- A repository that uses the wrapper commits four files: `headwaterw`, `headwaterw.cmd`, `.headwater/wrapper/headwaterw.ps1` and `.headwater/wrapper/engine.pin`. Their names are a promise from the first release that writes them.
- The three forms go in one release. With the `sh` form alone, the next release changes the set of files, and `--check` fails for each adopter.
- The verb can later verify the attestation before it writes the pin. That makes the day of the pin stronger and changes no file of the wrapper.
- A company that reports each use of `-ExecutionPolicy Bypass` reports the Windows form.
- The wrapper and the install script differ on a host with no SHA-256 tool. The wrapper stops, and the install script continues and says that it did not check the archive.
