![Headwater. Documentation you can validate.](.github/assets/headwater-social-preview.png)

**Check documentation on every commit, and AI agents get more tasks right.** Headwater is a command-line tool that checks your documentation as tests check code. It reports each missing field, broken link and unclassified file, with the repair. On held-out tasks in this repository, an AI agent with the documents and the engine passed 85% of sessions (56 of 66), against 20% (13 of 65) with neither. The check itself uses no language model.

[![CI](https://github.com/headwater-ai/headwater/actions/workflows/ci.yml/badge.svg)](https://github.com/headwater-ai/headwater/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/headwater-ai/headwater)](https://github.com/headwater-ai/headwater/releases/latest) [![License](https://img.shields.io/github/license/headwater-ai/headwater)](LICENSE)

![The first steps of the Headwater tutorial in a terminal: init, taxonomy vendor, taxonomy resolve and check](.github/assets/headwater-demo.gif)

*Recorded on 2026-12-24 with engine 0.18.0. This is a frozen recording, so the output of a later engine can differ from it. `.github/assets/headwater-demo.tape` records it again.*

## What problem this solves

Specs drift from code, rationale evaporates, standards multiply and contradict each other, and the AI assistants now reading that documentation as context inherit every one of those faults — silently, and at scale.

The usual answers are a style guide (unenforced), a wiki (unstructured), or a static-site generator (renders whatever you feed it). None of them can answer *"is this corpus still true?"*, because none of them know what kind of document anything is.

Headwater's premise: **make the structure of the corpus a machine-readable contract**, then derive everything else from it — validation, navigation, templates, AI instruction context, publishing, and the evidence that the whole thing is working.

## The three commitments

1. **Taxonomy is data.** What shelves exist, what document kinds live on them, what metadata they carry, what voice and lifecycle they obey, and how they may reference each other — all declared in one versioned schema. Two organizations with different documentation cultures run the same engine over different taxonomies. Customizing the taxonomy never means forking the tooling.

2. **The corpus is a graph.** Documents are typed nodes; front-matter references are typed edges. Every validation rule is a constraint on that graph, every query is a traversal of it, and every derived artifact (indexes, site navigation, AI rules, agent context) is a projection of it.

3. **AI assistants are readers in their own right, and measured ones.** The corpus feeds agents at intent time, read time, write time, and review time — and the system probes whether that context actually changes agent behavior, rather than assuming it does.

**Start here: [Your first governed corpus](https://headwater.tools/tutorial/)** ([source in this repository](docs/tutorials/your-first-governed-corpus.md)). Fourteen steps and about twenty minutes, from an empty directory to a passing check. CI runs every command on that page against the release it installs. The rest of the documentation is at <https://headwater.tools/>, and [`docs/spec/README.md`](docs/spec/README.md) indexes the specification.

## Install

**One line installs the binary on Linux and macOS, on x86_64 and ARM.** [The script](https://headwater.tools/install.sh) downloads the release archive for your machine and unpacks the binary into `~/.local/bin`. It checks the archive against the checksum published beside it when `sha256sum` or `shasum` is present. It never asks for root. To read the script before you run it, open that link. [The install page](https://headwater.tools/install/) has the routes for Windows, apt and cargo, and for a build from source. The steps below do the same download by hand, so that you can check the archive yourself.

```
curl -fsSL https://headwater.tools/install.sh | sh
```

**Download the binary. You need no Rust toolchain.** The release carries a static Linux archive for x86_64 and for ARM, a macOS archive for Apple silicon and for Intel, and a Windows zip. The block below installs `v0.18.0` on Linux x86_64 into `~/.local/bin`. On ARM Linux, put `aarch64-unknown-linux-musl` where the block says `x86_64-unknown-linux-musl`. On macOS on Apple silicon, put `aarch64-apple-darwin` where the block says `x86_64-unknown-linux-musl`. On macOS on Intel, put `x86_64-apple-darwin` where the block says `x86_64-unknown-linux-musl`. On Windows, use the PowerShell block below.

```
mkdir -p ~/.local/bin
curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/v0.18.0/headwater-v0.18.0-x86_64-unknown-linux-musl.tar.gz
tar -xzf headwater-v0.18.0-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater
```

Each archive has a `.sha256` file beside it on the release, which `sha256sum -c` reads, and `shasum -a 256 -c` on macOS. The archive holds the `headwater` binary and the license, and nothing else. It does not get you `taxonomy-source`, and the taxonomy paragraphs below say how to fetch it.

**On Windows, download the zip with PowerShell.** The block below installs `v0.18.0` into `$env:LOCALAPPDATA\Programs\headwater`. It runs in Windows PowerShell 5.1, which Windows 10 and 11 include, and in PowerShell 7. It downloads the zip and its `.sha256` file. The last line compares the hash that `Get-FileHash` computes with the checksum file. It unpacks the zip only when the two agree, and otherwise it stops with an error. The zip holds `headwater.exe` and the license. Add the directory to your `PATH`, or run `headwater.exe` by its full path.

```powershell
New-Item -ItemType Directory -Force -Path "$env:LOCALAPPDATA\Programs\headwater"
Invoke-WebRequest -UseBasicParsing -Uri https://github.com/headwater-ai/headwater/releases/download/v0.18.0/headwater-v0.18.0-x86_64-pc-windows-msvc.zip -OutFile headwater-v0.18.0-x86_64-pc-windows-msvc.zip
Invoke-WebRequest -UseBasicParsing -Uri https://github.com/headwater-ai/headwater/releases/download/v0.18.0/headwater-v0.18.0-x86_64-pc-windows-msvc.zip.sha256 -OutFile headwater-v0.18.0-x86_64-pc-windows-msvc.zip.sha256
if ((Get-FileHash -Algorithm SHA256 headwater-v0.18.0-x86_64-pc-windows-msvc.zip).Hash -eq (Get-Content headwater-v0.18.0-x86_64-pc-windows-msvc.zip.sha256).Split(' ')[0]) { Expand-Archive -Path headwater-v0.18.0-x86_64-pc-windows-msvc.zip -DestinationPath "$env:LOCALAPPDATA\Programs\headwater" -Force } else { throw 'the zip does not match its checksum, so nothing was unpacked' }
```

**Install it with apt on Debian or Ubuntu.** From `v0.4.1`, every engine release builds the `headwater` package. A release cut with the APT signing key set publishes it to a signed APT repository at `https://headwater.tools/apt`. A release cut without that key carries only the Debian package on its release page. The site then keeps the APT repository of the last signed release. It is for `amd64` only. After you install it, `apt upgrade` brings each new release. The block below runs on Debian 12 or later and Ubuntu 20.04 or later. The package itself also installs on Debian 11, and the `smoke-apt` release job holds that. On Debian 11 the block stops at `apt-get install -y ca-certificates curl`, because the Debian 11 security archive no longer serves those packages, and no download tool installs there. On Debian 11, download `headwater_<version>_amd64.deb` from the release page on another machine and copy it across. Then run `sudo apt-get install ./headwater_<version>_amd64.deb`, which needs no network and no `apt-get update`. A package installed this way gets no update from `apt upgrade`. The block installs `ca-certificates` and `curl` first, because a minimal image has neither. It runs each command with `sudo`, so where you are already root and have no `sudo`, as in a container, remove `sudo` from each line.

```
sudo apt-get update
sudo apt-get install -y ca-certificates curl
sudo install -d -m 0755 /etc/apt/keyrings
sudo curl -fsSL -o /etc/apt/keyrings/headwater-archive-keyring.asc https://headwater.tools/apt/headwater-archive-keyring.asc
echo "deb [signed-by=/etc/apt/keyrings/headwater-archive-keyring.asc] https://headwater.tools/apt stable main" | sudo tee /etc/apt/sources.list.d/headwater.list
sudo apt-get update
sudo apt-get install -y headwater
headwater --version
```

The package installs the static Linux binary of the newest release at `/usr/bin/headwater`. It also holds the license and the shell completions for bash, zsh and fish, and it carries no taxonomy.

**The alternative, if you already have a Rust toolchain.** Every workspace crate is on crates.io, published in dependency order by `.github/workflows/publish-crates.yml`.

```
cargo install headwater-cli --locked
```

The command needs nothing this repository ships: no clone, no toolchain floor beyond what `cargo` itself resolves from the crate's declared `rust-version`. It gets you the `headwater` binary alone, at whatever the newest published version is. `--locked` builds it with the dependency versions that the release was published and tested with. A later release or a yank of a dependency then cannot break the install, and a yanked version only prints a warning.

**A fixed version built from source, with the taxonomy package beside it.** `v0.18.0` is the newest tagged release, and the block below builds it from source. It needs a Rust toolchain at **1.91 or later**, a floor `engine/README.md` explains and `engine/Cargo.toml` declares.

```
git clone https://github.com/headwater-ai/headwater.git
cd headwater
git checkout v0.18.0
cargo build --release -p headwater-cli --manifest-path engine/Cargo.toml --locked
```

The binary lands at `engine/target/release/headwater`, and `headwater --version` prints the number the tag names. The taxonomy package is verified through its own tag namespace. The notes of an engine release state the `release.digest` of the package in that tag's tree. That package can be older than the newest taxonomy release, so pin the digest that the taxonomy release states. [The release for `taxonomy/headwater-standard/v5.12.2`](https://github.com/headwater-ai/headwater/releases/tag/taxonomy/headwater-standard/v5.12.2) states `sha256:f4b48957648fbe75693e01421dd2be353513c94e90fc88d185c6ca191248fd97`: the value of the `release.digest` field inside `.headwater/packages/headwater-standard/release.yml` in the tree that tag names. It is not what `sha256sum` prints for that file, because the field covers the files the record lists and cannot cover the record itself.

The binary alone gets you the rest of the way there, with nothing else required. From `v0.2.1`, the `vendor` verb takes the `https://` location of the release's zip and fetches it itself: `headwater taxonomy vendor https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v5.12.2/headwater-standard-5.12.2.zip --expect <digest>`. It checks every file against the digest, installs the package into `.headwater/packages/headwater-standard`, and pins the digest in `.headwater/taxonomy.yml`. A digest that does not match exits 1, names both values and writes nothing. Where your organization allows no fetch from GitHub, get the zip by the route it does allow — a mirror, an air-gapped copy — and unpack it into `.headwater/packages/headwater-standard`. Then run `headwater taxonomy vendor .headwater/packages/headwater-standard --expect <digest>`, which checks the same digest with no network at all. The tutorial's step 3 runs the location form. `tools/headwater-bootstrap.sh` fetches nothing any more: for one release it stays at its path and prints the `vendor` command to run instead.

**An engine tag pins whatever `headwater/standard` version happened to ship with it, which is not always the newest one.** An engine tag is cut when the engine changes, not when the taxonomy does, so the version a `v<n>` tag carries can lag behind the version `taxonomy-source/headwater-standard/package.yml` states on the default branch for as long as nobody cuts the next engine release — [#757](https://github.com/headwater-ai/headwater/issues/757) is that gap, and it is a gap in the route rather than in the package. `taxonomy/headwater-standard/v<version>` is a second tag namespace, distinct from `v<version>` so the two never collide, cut independently by whoever maintains `headwater/standard` whenever they choose to publish a fixed version of it alone: no engine version bump and no engine tag required. `.github/workflows/release-taxonomy.yml` ([#760](https://github.com/headwater-ai/headwater/issues/760)) runs `headwater taxonomy publish` against `taxonomy-source/headwater-standard`, and attaches `headwater-standard-<version>.zip` to the tag's GitHub release, with the `release.digest` value printed in the release notes. `headwater taxonomy vendor https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v<version>/headwater-standard-<version>.zip --expect <digest>` fetches that zip and installs it, with `headwater` `v0.2.1` or later. The tutorial's step 3 fetches [`taxonomy/headwater-standard/v5.12.2`](https://github.com/headwater-ai/headwater/releases/tag/taxonomy/headwater-standard/v5.12.2).

**What each engine release carries.** `.github/workflows/release.yml` attaches six archives to every tag whose name starts with `v`, each beside a checksum for `sha256sum -c`, and each archive holds the `headwater` binary and the license. `headwater-<tag>-x86_64-unknown-linux-musl.tar.gz` is a static Linux build that needs no particular C library, beside `headwater-<tag>-x86_64-unknown-linux-musl.tar.gz.sha256`. `headwater-<tag>-aarch64-unknown-linux-musl.tar.gz` is the same static build for ARM Linux, beside `headwater-<tag>-aarch64-unknown-linux-musl.tar.gz.sha256`. `headwater-<tag>-aarch64-apple-darwin.tar.gz` is for macOS on Apple silicon, beside `headwater-<tag>-aarch64-apple-darwin.tar.gz.sha256`. `headwater-<tag>-x86_64-apple-darwin.tar.gz` is for macOS on Intel, beside `headwater-<tag>-x86_64-apple-darwin.tar.gz.sha256`. `headwater-<tag>-x86_64-unknown-linux-gnu.tar.gz` is `x86_64` Linux built on `ubuntu-24.04`, so it needs glibc 2.39 or later, beside `headwater-<tag>-x86_64-unknown-linux-gnu.tar.gz.sha256`. `headwater-<tag>-x86_64-pc-windows-msvc.zip` is for Windows on `x86_64`, beside `headwater-<tag>-x86_64-pc-windows-msvc.zip.sha256`. It is a zip and not a tarball, and it holds `headwater.exe` and the license. It links the C runtime statically, so it needs no Visual C++ redistributable. The workflow runs every archive except the glibc one on a host that did not build it and has no Rust toolchain, once with `--version` and once with `headwater check` over a fixture corpus, and it creates no release until each one runs. `v0.8.6` is the first tag that carries all six. From `v0.2.0` to `v0.8.5`, each tag carries the glibc, the x86_64 musl and the Apple silicon archives alone. `v0.1.2` carries the glibc archive alone, and `v0.1.1` carries none after its release collided with an immutable release object. [The releases page](https://github.com/headwater-ai/headwater/releases) is where you see which tags carry a binary.

The tutorial installs from the same release download as the first block above, and it names `cargo install` only as the alternative. It pins the version it downloads. CI downloads that same release and runs every other block of the tutorial against it, not against the engine on the default branch.

## Status

> **The engine runs, and what it adds for an AI agent has been measured.** This repository types its own corpus, checks it on every commit, and scaffolds, explains, routes, generates and exports it.
>
> On tasks that were held out until the measurement, an AI agent passed 56 of 66 sessions with the documents and the engine, against 13 of 65 with neither. The gain is uneven across the eleven kinds of task that were measured. Compared with the documents alone, what `headwater init` installs helped on two kinds, both of them changes to code. It hurt on one, the replacement or retirement of a document. On seven it made no difference that the measurement could detect. The last kind cannot be done with the documents alone, so it has no comparison. Every session ran one model on this one repository, so the result says nothing yet about another model or another corpus. [The evaluation](docs/evaluations/what-the-additive-campaign-measured-for-the-eleven-actions-headwater-supports.md) gives each figure and how it was measured.
>
> The work still open is on [the milestones page](https://github.com/headwater-ai/headwater/milestones).

## License

Code is licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).

The prose under `docs/` is licensed under Creative Commons Attribution 4.0 International. See [`docs/LICENSE`](docs/LICENSE). Code samples inside that prose stay under Apache-2.0, so copying an example into your own project carries no attribution obligation.

Contributions arrive under the [Developer Certificate of Origin](https://developercertificate.org/), with a `Signed-off-by` line and no contributor license agreement. [`CONTRIBUTING.md`](.github/CONTRIBUTING.md) states why. [`SECURITY.md`](.github/SECURITY.md) carries the disclosure process, and [`TRADEMARKS.md`](TRADEMARKS.md) states the trademark position, which is that there is no registered mark.

[Q11](docs/spec/decisions.md#q11--license-and-distribution-posture) records the reasoning behind both licenses.
