---
id: HW-PHOW-cut-a-release
status: current
status_since: 2026-09-27
summary: "Cut each release in two pull requests: the version first, then the v* or taxonomy tag, then the install text and pins that name it. A release branch merges only main."
last_verified: 2026-10-19
title: "Cut a release"
relations:
  traces_to:
    - HW-PD-0036
    - to: engine/crates/cli/tests/publish_order.rs
      verified_revision: sha256:9342c291fb4427e119d04533e0ae3d0d415a738ecbbda2b3b61946e540b7f496
    - to: engine/Cargo.toml
      verified_revision: sha256:3306fe46acc9f05aad06f032340b261c83a964cf4b69a37804594eded22b2054
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the v0.3.0 release of 2026-09-26 and the workflow files that it names"
---

# Cut a release

**Audience:** a contributor to this repository who did not cut the last release. An adopter of Headwater needs no step of this guide, and the consumer surface in `.headwater/overlay.yml` does not list it. An adopter gets the result: each release has a changelog entry, a binary, the crates on crates.io and an install line that works.

This repository cuts two kinds of release. An engine release ships the `headwater` binary and the crates. A taxonomy release ships the `headwater/standard` package. Each kind has its own tag namespace and its own workflows, and you can cut one without the other. The steps below come from the v0.3.0 release of 2026-09-26 and from the workflow files that they name. Where this page and a workflow file disagree, the workflow file is correct and this page is stale.

## Before you start

Four workflows under `.github/workflows/` take part in a release. A pushed tag starts three of them, and a person starts the fourth by hand.

| workflow | what starts it | what it does |
|---|---|---|
| `.github/workflows/release.yml` | `v*` | Builds six archives and a Debian package, runs six smoke jobs on hosts that did not build them, and creates the GitHub release. Five smoke jobs run an archive with `--version` and with `headwater check` over a fixture corpus, and the sixth installs the package through APT. With the `APT_SIGNING_KEY` secret set, it also signs the APT metadata. |
| `.github/workflows/publish-crates.yml` | `v*` | Publishes every workspace crate to crates.io, leaves first, in the order that its `order` variable states. |
| `.github/workflows/release-taxonomy.yml` | `taxonomy/headwater-standard/v*` | Publishes `taxonomy-source/headwater-standard` at the tagged commit and attaches the zip to the release. |
| `.github/workflows/yank-crates.yml` | `workflow_dispatch` | Yanks the crate versions that a person names. No push and no tag starts it. |

`sh tools/repo/release-guide-fixtures.sh` holds this table against the `on:` block of each workflow, in both directions. A new release workflow without a row here fails that suite.

A tag matches one of the two patterns at most. So an engine tag never starts the taxonomy workflow, and a taxonomy tag never starts an engine workflow. Both engine workflows take `workflow_dispatch` with a `tag` input too. `release-taxonomy.yml` does the same. Use that input to run a workflow again for a tag that exists already. [HW-DR-0088](../../decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md) records why the two namespaces are apart, and [HW-PD-0012](../decisions/0012-the-release-workflows-are-separate-from-ci-one-tag-value-serves-both-entry-points-and-fixtures-read-them-statically.md) records why the workflows are files apart from CI.

**The release gate holds each of the three workflows that a tag starts.** `release.yml`, `publish-crates.yml` and `release-taxonomy.yml` each have a `gate` job. That job runs `sh tools/ci/release-gate.sh` on the commit of the tag, and the job that publishes needs it. So a tag that the gate refuses creates no engine release, publishes no crate and creates no taxonomy release. `yank-crates.yml` has no `gate` job, because it publishes nothing. [HW-PD-0036](../decisions/0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) records the rule, and `sh tools/ci/release-gate-fixtures.sh` holds the three workflows to it.

Before an engine release, make sure that these conditions are true:

- The version milestone for the release is closed, and the owner said yes to the release. The `RELEASE READY` line in `.claude/agents/headwater-product-owner.md` is where that question starts.
- CI on `main` is green. A merge does not wait for every suite, so step 6 of the engine release reads the commit that you tag.
- You have push access to tags on `headwater-ai/headwater`. The crates.io token is the `CARGO_REGISTRY_TOKEN` secret, and only the workflows use it.

## The script that does the mechanical steps

`tools/repo/release.py` does the steps of an engine release that need no judgment. Use it for a release that keeps the `headwater/standard` package. The steps below stay the reference, and they say why each step exists.

| command | what it does | steps |
|---|---|---|
| `python3 tools/repo/release.py prepare <version>` | On a clean branch `release-<version>`, it moves the version in the manifest, the lock and the recorded fixtures. It drafts the changelog entry. | 1 to 4 |
| `python3 tools/repo/release.py publish <version> <sha>` | It waits for CI, runs the gate, pushes the tag, waits for both workflows and then runs `verify`. | 6 to 8 |
| `python3 tools/repo/release.py verify <version>` | It reads the release page, one archive, crates.io, the APT repository and the release index. | 8 |
| `python3 tools/repo/release.py text <version>` | On a clean branch, it runs the new installer. It moves the install lines, the pinned digest and the rendered tutorial. | 9 |

A person or an agent does the rest:

- Edit the draft of the changelog entry, because the script only copies the text of each pull request.
- For a minor or a major version, move the `engine` line of `.headwater/taxonomy.yml` before you commit.
- Read each `READ`, `HAND`, `EDIT` and `left` line that the script prints.
- Open and merge the two pull requests. CI walks the tutorial against the release, so a count that moved fails there.

## Steps

### A release is two pull requests

Each release, of the engine or of the taxonomy, is two pull requests with the tags between them:

1. **The release pull request.** It holds the version, the lock, the re-recorded fixtures, the changelog entry and the `engine` range in `.headwater/taxonomy.yml`. For a taxonomy release, it holds the publish, the pin, the vendored package and the resolve. It names no new tag in an install line or in a pin file. For an engine release, it also holds the constants in `engine/crates/resolve/src/first_run.rs`, which [the order of the two tags](#how-the-two-releases-depend-on-each-other) governs.
2. **The tags.** Push them on the merged commit.
3. **The install-text pull request.** It holds the install lines of engine step 9 and the four pin files of taxonomy step 5. It also holds the output blocks and the counts that the release-mode walk of the tutorial reports. It holds the page that `python3 tools/site/render-tutorial.py` writes, and the demo tape.

Do not put the two pull requests into one. Groups 4b, 6 and 13b of `tools/repo/readme-fixtures.sh` read the tag that a page names, so a page that names a tag before it exists fails. The `headwater check (advisory)` job is a required check, and a merge is a direct squash merge of a head whose required checks passed ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)). So a release pull request that names its own tag can never merge. The first form of #2482 (v0.13.0) did this and could not merge. The pairs #2482 and #2486 (v0.13.0), and #2490 and #2491 (v0.14.0), are the model.

**A release branch merges only `main`, never the head of an open pull request.** The v0.12.0 release branch merged the head of #2421, and #2427 then met the same files again as an add/add conflict. On a branch named `release-*`, `sh tools/run/pre-pr.sh` reads each merge on the branch. It fails at its merge step when a merge brings in a commit that `origin/main` does not hold.

### The engine release

1. **Bump the version on a branch.** Change `version` under `[workspace.package]` in `engine/Cargo.toml`. Change the `version` of each internal crate under `[workspace.dependencies]` in the same file to the same value. Cargo does not derive these values from `[workspace.package] version`. A test in `engine/crates/cli/tests/publish_order.rs` holds each entry at that version, and it names each entry that you did not change. When the bump moves the minor or the major version, also move the `engine` line of `.headwater/taxonomy.yml` in the same commit. This repository asks for the caret range of the engine it builds, so engine 0.6.0 needs `engine: ">=0.6 <0.7"`. A test in `engine/crates/cli/tests/engine_requirement.rs` fails and names the file when the line does not admit the new version.
2. **Update the lock.** Run a build with the engine manifest, so that `engine/Cargo.lock` records the new versions. Commit the lock.
3. **Re-record the fixtures and the records that print the version.** Build the engine at the new version. Run the workspace suite with `HEADWATER_BLESS=1`, as [DEVELOPING.md](https://github.com/headwater-ai/headwater/blob/main/DEVELOPING.md) says. Then run `headwater generate --root .`. The records under `docs/probe-results/` state "Graded by grader <version>". That is the version of the grader and not of the engine, so a release does not move them. Read the diff. In v0.3.0 this moved six recorded fixtures, and each change was the version string only. In v0.5.0 it also moved two records under `docs/probe-results/`.
4. **Write the changelog entry from the bodies of the merged pull requests.** A build does not edit `site/changelog/index.html`. It puts its text under the heading `## Changelog` in the body of its pull request, and `.claude/agents/hw-build.md` states that rule. To collect the texts, run this loop with the tag of the last engine release:

        git fetch origin --tags
        git log --reverse --format=%s v<previous>..origin/main | sed -n 's/.*(#\([0-9]*\))$/\1/p' | while read -r n; do
            echo "== #$n"
            gh api "repos/headwater-ai/headwater/pulls/$n" --jq .body | tr -d '\r' |
                awk '/^## /{ p = ($0 == "## Changelog"); next } p'
        done

    The loop prints each pull request in merge order, and its text below it. The text `none` means that an adopter meets nothing. If no text follows a number, the body has no `## Changelog` heading. Read that pull request, and decide what an adopter meets. A pull request that merges after you run the loop is not in the entry. Thus, run the loop again immediately before you merge the release pull request. If step 6 tags a commit after that merge, the pull requests between the two commits are in this release and not in its entry. The loop for the next release starts at the new tag and does not find them. Add their texts to this entry in the pull request of step 9.

    Add an `<h2>` section for the new version at the top of `site/changelog/index.html`. Link the release page for the tag, give the date, and put the texts together in one account of what an adopter meets. The v0.3.0 entry is the model. Write the heading as `<h2>v<version></h2>` and nothing more, because the site build stops at a heading of another form.

    **A reader first sees the entry after the release, and not at the merge.** The site build serves an entry only when `releases.json` lists its version, and that list has published releases only. The deploy of the merge in step 5 runs before the release exists, so it holds the entry back. The `deploy-site` job of `release.yml` runs after the `publish` job, and a reader sees the entry when that deploy finishes. A preview of the release pull request is the same build, so it does not show the entry. To read the draft in a browser, open the committed `site/changelog/index.html`.
5. **Merge the release pull request.** This is the first of the [two pull requests](#a-release-is-two-pull-requests), and it does not change the install text. It changes these classes of file: `engine/Cargo.toml`, `engine/Cargo.lock`, the recorded fixtures under `engine/crates/*/fixtures/`, and `site/changelog/index.html`. The number of files is different for each release, so this page does not give one. Pull requests #1124 (v0.2.1) and #1169 (v0.3.0) show the shape, and none of their files is an install page.
6. **Choose the commit to tag.** Use a commit on `main` that carries the version bump, and run the release gate on it:

        sh tools/ci/release-gate.sh <sha>

    The gate passes a commit only when it has a green `push` run of `CI` on `main` and a green run of `Engine tests (Windows)`. A green check on the pull request is not sufficient. The `push` run on `main` is the only run of four suites that a pull request skips, and [DEVELOPING.md](https://github.com/headwater-ai/headwater/blob/main/DEVELOPING.md) names them. A merge waits only on the two required checks, and the Windows tests run on `main` after the merge. If the gate refuses, it prints the run that is missing. Wait for that run, and run the gate again. [HW-PD-0036](../decisions/0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) records the rule. The `STANDARD_VERSION` of that commit in `engine/crates/resolve/src/first_run.rs` must be the newest taxonomy tag, because `headwater init` prints that package for as long as this engine is in use. If it is older, do the steps under [the order of the two tags](#how-the-two-releases-depend-on-each-other) first. For v0.3.0 the owner tagged the head of `main`, and not the merge commit of the release pull request. Both are correct if both conditions are true.
7. **Tag and push.** Use an annotated tag:

        git tag -a v<version> -m "Release v<version>"
        git push origin v<version>

    The tag starts `release.yml` and `publish-crates.yml`. Each one refuses a tag that does not agree with `[workspace.package] version`. `release.yml` compares the tag with what the binary prints. `publish-crates.yml` compares the tag with what `cargo metadata` reads. [HW-PD-0010](../decisions/0010-each-release-workflow-compares-the-tag-with-the-version-its-artifact-states-and-refuses-an-empty-reading.md) records the guard and why it refuses an empty reading. Each of the two workflows has a `gate` job, and its `publish` job needs that job. The `gate` job runs the gate of step 6 on the commit of the tag. So a tag that step 6 refused creates no release and publishes no crate.
8. **Wait until both workflows are complete, and confirm what they shipped.** Do the first three checks under [How to know it worked](#how-to-know-it-worked). They confirm that the release has every archive, that crates.io has every crate at the new version, and that the site serves the new package. If a check fails, go to [When a step fails](#when-a-step-fails) and do not continue. For v0.3.0 the first publish attempt stopped 15 minutes after the tag, and the crates were complete 6 minutes after that.
9. **Move the install text last.** Change each install line from the previous tag to the new tag. To find each line, run this search with the version of the last release, and put a backslash before each dot:

        git grep -nE '(^|[^0-9.])v?<previous>([^0-9]|$)'

    For v0.5.0 the pattern is `(^|[^0-9.])v?0\.5\.0([^0-9]|$)`. The search finds the version with a `v` and without one, in a command and in prose. For the move from v0.4.1 to v0.5.0 in #1395, it found all 19 lines that the move changed, in 35 lines of 13 files. So the search also finds lines that you must not change. Change only a line that installs the engine or names the release that the page installs. Do not change a line that records history, such as an older entry in `site/changelog/index.html` or a record under `docs/probe-results/` or `docs/probe-runs/`. Do not change a test fixture under `tools/`, or a lock file of another project. Pull request #1395 is the model. The last group of `tools/repo/release-guide-fixtures.sh` takes this search from this page. It runs the search on `README.md`, on the tutorial and its rendered page, on `site/index.html`, on `site/install/index.html` and on `site/install.sh`. It also runs the search on `docs/how-to/wire-headwater-check-into-your-own-workflow.md`, because its workflow example pins the action and the engine at a release tag. The group fails when the search does not find a line that names the release that `README.md` checks out. Then walk the tutorial at the new release binary with `HEADWATER_TUTORIAL_RELEASE=1 sh .claude/tutorial/fixtures.sh`. In this mode the script downloads the archive that the tutorial page names, and it runs the page against that binary. CI runs the page in the same mode. Change each output block and each number in the prose that the walk reports, in the same pull request as the install text. A change on the default branch to an output that the tutorial shows waits for this step. It does not change the tutorial before this step. If the walk passes, set `last_verified` in the front matter of `docs/tutorials/your-first-governed-corpus.md` to the date of the walk, and run `python3 tools/site/render-tutorial.py`. If the walk fails, do not change the date. Do not change a date inside an output block. It stays `2026-09-09`, because the walk replaces the date of each run with that date. The driver of the walk fails a block that shows a different date.

    Do not move `FIXTURE_TAG` in `.github/workflows/integrations-headwater-check.yml` or in `.github/workflows/integrations-headwater-upkeep.yml`. `integrations/headwater-check/fixtures/build-decisive-fixture.sh` runs the binary of that tag. Each `FIXTURE_TAG` is a test pin, and a release does not move it ([#1348](https://github.com/headwater-ai/headwater/issues/1348)).

    Group 4 of `tools/repo/readme-fixtures.sh` requires that the tag which `README.md` pins resolves on the remote, or that the page says the tag is not cut. [DEVELOPING.md](https://github.com/headwater-ai/headwater/blob/main/DEVELOPING.md) states that exclusive or. That group reads the tag only. It does not read the archives or the crates, so a green CI run on this change is not the confirmation of step 8. Group 11 requires that the install panels of `site/install/index.html` start with the download lines of `README.md`, line for line. It also requires that they download the release that `README.md` checks out. It requires that the default release of `site/install.sh` is that release too. It requires that `site/index.html` and the top of `site/install/index.html` run the line that pipes that script to `sh`. It also requires that `site/install/index.html` names the APT sources line, the keyring URL, the keyring path and the package that `README.md` names. So a change that moves the tag in one file and not in the other fails. If you merge this change before step 8, the download line in `README.md` can give a 404, and `cargo install headwater-cli` can install an older version.

    Group 13 of `tools/repo/readme-fixtures.sh` reads the tutorial and its rendered page. Each engine tag in them must be the tag that `README.md` downloads and checks out. The "This installs version" line must name that version. Group 13 also requires that the tag in `README.md` is the newest release tag in the clone, or the tag before it. So CI stays green between the tag push of step 7 and this step. A release that skips this step fails when somebody pushes the next tag.

The asset names follow the pattern `headwater-<tag>-<target>.tar.gz`. The Windows asset is `headwater-<tag>-<target>.zip`, because a Windows user can open a zip with no added tool. Each archive has a `.sha256` file beside it. The matrix in `release.yml` is the list of targets. Group 7 of `tools/repo/readme-fixtures.sh` holds that list against the archives that `site/install/index.html` offers, so this page does not copy it. The same group reads the archive that `README.md` downloads.

The release also carries the Debian package `headwater_<version>_amd64.deb`, where a pre-release hyphen in the version becomes `~`. When the `APT_SIGNING_KEY` secret is set, the release also carries `Packages`, `Release`, `InRelease` and `Release.gpg`. After the `publish` job creates the release, the last job of `release.yml` deploys the site from `main`. That deploy copies these files into `https://headwater.tools/apt/`, and it shows the changelog entry of the release, so no other push to `main` is necessary. The deploy of the merge in step 5 runs before the release exists, so it serves the release before this one. When the secret is not set, the `publish` job prints a warning that names it. [HW-DR-0094](../../decisions/0094-the-apt-repository-is-served-from-headwater-tools-and-signed-by-a-subkey-the-owner-s-offline-key-certifies.md) is the decision, and [Rotate or revoke the APT signing subkey](rotate-or-revoke-the-apt-signing-subkey.md) is the procedure for the key.

### The taxonomy release

The four-step process in the header of `.headwater/packages/headwater-standard/package.yml` is the maintenance loop. A taxonomy release adds a tag to its result.

1. **Change the version in the source.** Every change to the package takes a new version, and a raise of `requires_engine` at an engine release is a change too. `headwater taxonomy vendor` refuses different bytes under the version already installed ([HW-DR-0130](../../decisions/0130-every-change-to-a-published-package-takes-a-new-version-and-one-version-names-one-digest.md)). Set `version` in `taxonomy-source/headwater-standard/package.yml`. Set the same version in the `from.package` line of `taxonomy-source/headwater-standard/assemblies/starter/assembly.yml`, because the resolver refuses a recipe that pins a different version. Then set it in the recipe and the diagram under *An assembly has two consumption forms* in [distribution and federation](../../spec/distribution-and-federation.md#an-assembly-has-two-consumption-forms). The test `distribution_assembly_recipe.rs` in `engine/crates/resolve/tests/` fails until [distribution and federation](../../spec/distribution-and-federation.md) prints the recipe that the file declares.
2. **Publish, pin, vendor and resolve.** Do the four steps in the order that the header of `.headwater/packages/headwater-standard/package.yml` gives. If your branch already vendored this version and you must change the source again before the merge, first run `git checkout origin/main -- .headwater/packages/headwater-standard`. That restores the version that `main` has installed, so `vendor` accepts the new bytes of your version. Then do the four steps again. Commit the result on a branch and merge it. This is the release pull request of [the two](#a-release-is-two-pull-requests), and it changes none of the four files of step 5.
3. **Tag the merged commit and push.** First run `sh tools/ci/release-gate.sh <sha>` on the merged commit, as step 6 of the engine release says, and tag only a commit that it passes. Use the tag `taxonomy/headwater-standard/v<version>`. The `gate` job of `release-taxonomy.yml` runs the same gate on the commit of the tag, and the `artifact` job needs it. So the workflow builds nothing for a tag that the gate refuses. The workflow publishes again at the tagged commit, for the reason in [HW-DR-0089](../../decisions/0089-a-taxonomy-release-publishes-the-source-at-the-tagged-commit-and-never-ships-the-vendored-copy.md). Its release notes state the digest ([HW-DR-0090](../../decisions/0090-each-release-states-in-its-notes-the-release-digest-that-a-consumer-pins.md)). It refuses a tag whose version is not the version that `publish` wrote. It creates the release with `--latest=false`, so the newest engine release stays the latest release, which the site copies its APT repository from ([#1449](https://github.com/headwater-ai/headwater/issues/1449)).
4. **Confirm the artifact.** Do the last check under [How to know it worked](#how-to-know-it-worked): the release has the zip, and its notes state the digest.
5. **Move the pinned taxonomy tag and digest last, and do it at once.** Three files name the taxonomy version: `docs/tutorials/your-first-governed-corpus.md`, `site/tutorial/index.html` and `.github/assets/headwater-demo.tape`. A fourth file, `.claude/tutorial/drive.py`, reads the version from the tutorial page. `standard_pin_files` in `tools/repo/readme-fixtures.sh` is the list of all four. `README.md` names no taxonomy version and no digest, and group 16 of that script fails when the page names one. When an engine release follows this taxonomy release, do this step in the install-text pull request of that engine release. The tutorial shows what `headwater init` of a published engine prints, so its walk fails on a package that this engine does not name. Change the version and the digest only after step 4. Then run `python3 tools/site/render-tutorial.py`, and record the demo again with the command in the header of the tape. Group 6 of that script runs the `vendor` command of the tutorial. It uses the package in the tree of the pinned tag, so a digest from a different tag fails. Group 8 fails when the four files do not name one version. It also fails when that version is not the newest release tag in the clone or the tag before it. And it fails when one of the first three files names no version. A pre-release tag such as `v4.13.0-rc.1` is not a release tag, so group 8 does not read it. So CI stays green between the tag push of step 3 and this step, as group 13 keeps it green for the engine. A taxonomy release that skips this step fails when somebody pushes the next taxonomy tag. Then walk the tutorial with `HEADWATER_TUTORIAL_RELEASE=1 sh .claude/tutorial/fixtures.sh`, and change each output block and each count in the prose that the walk reports. These counts change in this pull request, and not in the pull request of step 2. The tutorial vendors the package by its tag, so the walk cannot read a new count before the tag exists. Do not write version history in these files, such as the first release that had a feature. Group 8 reads each version in them, so a line of history fails it at the next release.

### How the two releases depend on each other

The workflows do not depend on each other, and a taxonomy release needs no engine version bump. The one link is `requires_engine` in `taxonomy-source/headwater-standard/package.yml`. Raise that floor in the same change that makes the package use a member that older engines do not read, to the first engine version that reads it. Give the package a new version in that change. Package 4.27.0 declares a `relation_view` with `relations`, which engines before 0.7 refuse, so its floor is `>=0.7` ([#2081](https://github.com/headwater-ai/headwater/issues/2081)). When a package version raises that floor, merge the version bump of the engine that satisfies it first.

**Push the taxonomy tag before the engine tag.** The engine prints the address and the digest of the last released package, as constants in `engine/crates/resolve/src/first_run.rs` ([HW-DR-0170](../../decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md)). They exist only after the taxonomy tag, and a published engine keeps them. When you release both, use this order:

1. Merge the release pull request. It can hold the engine version and the package version together.
2. Push the taxonomy tag on the merged commit, and confirm the artifact.
3. Set `STANDARD_VERSION`, `STANDARD_LOCATION` and `STANDARD_DIGEST` to that release in a second pull request. Record `infer-no-headwater.err` again, and merge.
4. Push the engine tag on that second commit.
5. Merge the install-text pull request, with the new engine tag and the new package version together.

When the package is out before the engine release starts, the release pull request holds the constants and step 3 is not necessary. For v0.16.0 the engine tag came first, so its `headwater init` names package 5.11.0, and v0.16.1 corrected it. Group 8 of `tools/repo/readme-fixtures.sh` lets the constants lead the pages, and it fails when they are older than the pages.

**Which package versions get a tag.** Leave a `headwater/standard` version untagged when it adds rules that an engine inside its `requires_engine` floor does not run, and tag every other version ([the rule](https://github.com/headwater-ai/headwater/issues/2270#issuecomment-7455323754), refining [the first ruling](https://github.com/headwater-ai/headwater/issues/2023#issuecomment-7370904507)). A tag on such a version lets it install on an engine that skips some of its rules and reports nothing. On [PR #2245](https://github.com/headwater-ai/headwater/pull/2245), engine v0.8.6 installed package 5.8.0 and skipped six of its rules. So raise the floor in the change that needs it, and tag that version, as for 5.6.1 and 5.8.1. Also tag a version that needs no raise, as for 5.9.0. An engine release needs no new taxonomy release. [HW-DR-0088](../../decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md) is the record of this rule.

## When a step fails

**A crates.io publish stops partway.** Run the failed job again. Do not yank. The loop in `publish-crates.yml` skips each crate that crates.io already has at this version. So a second run starts where the first run stopped. For v0.3.0, the first attempt stopped at `headwater-compat`, because the crates.io index did not yet list `headwater-scaffold` after a fixed 30-second wait. Four crates were not published. For v0.4.0, the first attempt stopped at `headwater-import` for the same reason. In both releases, a second run of the failed job published the rest. The loop now waits until the index lists each dependency. When the index is too slow, the loop stops with an error that names the dependency. After the second run, go back to step 8 and do both checks again before you do step 9. [HW-PD-0011](../decisions/0011-crates-publish-in-one-fixed-order-that-a-test-holds-and-a-rerun-continues-where-the-last-run-stopped.md) records the fixed order, the skip and both waits. The loop waits out a 429 from crates.io and tries again, and [HW-OBL-0182](../../obligations/0182-the-publish-crates-retry-loop-has-no-retry-ceiling.md) records that this wait has no ceiling.

**A `gate` job refuses the tag.** `release.yml`, `publish-crates.yml` and `release-taxonomy.yml` each have one. The job log names the run that is missing on the commit of the tag. The refused workflow published nothing, because the job that needs `gate` did not run. Each workflow asks the gate for itself, so one of the two workflows of an engine tag can pass while the other is refused. Do the checks under [How to know it worked](#how-to-know-it-worked) to see what exists. If the run is in progress, wait until it is complete. If a run of `Engine tests (Windows)` was cancelled, or the commit has none, start one with `gh run rerun <run-id>` or with `gh workflow run engine-windows.yml --ref <tag>`. Then run the failed jobs of each refused run again with `gh run rerun <run-id> --failed`. That command runs the `gate` job again, and then the job that publishes. An engine tag starts a run of `release.yml` and a run of `publish-crates.yml`, so run the command for each one that the gate refused. If a run is red, read its log first. Run it again only when the cause was the runner and not the commit. When the cause is a defect of the commit, no later run makes that commit pass. Fix `main` forward, and cut a new patch version from a commit that the gate passes. For a taxonomy tag, the new version is a new version of the package. A taxonomy tag on a commit that `main` got before 2026-12-23 has no Windows run of its own, so start one for it as above.

**No hosted runner took a job.** GitHub cancels such a job after 15 minutes, and the job shows zero steps. In the run of v0.20.1, this happened to the job "The macOS archive runs on a host that did not build it", and the `publish` job was skipped. Run `gh run rerun <run-id> --failed`. The command `release.py publish` does this itself, five times at most.

**A release has no archive, or an archive is wrong.** Run `release.yml` by hand with the `tag` input. It attaches the archives to a tag that exists, and it cuts no new tag. Its `gate` job must pass the commit of the tag first, as the paragraph above says. A commit that `main` got before 2026-12-23 has no Windows run of its own, so start one for it. With `publish` set to `false`, it builds and runs the smoke jobs and creates no release. The header of `release.yml` gives the command. A hand run cannot repair a tag that already has a release, because GitHub makes a release immutable when it is created. To run again, delete the release, keep the tag, and run the workflow. [HW-PD-0009](../decisions/0009-a-release-gets-all-its-assets-in-one-create-call-and-a-person-deletes-it-to-run-again.md) records why.

**A crate version can never become complete.** Only then use `yank-crates.yml`. Version 0.1.0 is the example: it was published before `headwater-compat` could be, and 0.1.1 replaced it. A yank hides a version from a new `cargo add`. It deletes nothing, and a lockfile that names the version continues to work. A crate that is complete but wrong gets a new patch version and no yank.

## How to know it worked

- `gh release view v<version> --json url,assets` lists six archives and six `.sha256` files, one pair for each row of the matrix in `release.yml`. It also lists `headwater_<version>_amd64.deb`, and, when the `APT_SIGNING_KEY` secret is set, `Packages`, `Release`, `InRelease` and `Release.gpg`.
- For each crate in the `order` variable of `publish-crates.yml`, `https://crates.io/api/v1/crates/<name>` reports the new version as `max_version`. The crates.io API refuses a request that has no `User-Agent` header, so send one.
- When the `APT_SIGNING_KEY` secret is set, `https://headwater.tools/apt/dists/stable/main/binary-amd64/Packages` has the line `Version: <version>`, with `~` for a pre-release hyphen. The `Release` file beside it does not state a package version, but its `Date` is the time of the `publish` job. The `deploy-site` job of `release.yml` puts these files on the site after the release exists. If that job failed, run it again from the run page of `release.yml`.
- `https://headwater.tools/changelog/` shows the entry for the new version. If `site/changelog/index.html` has the entry and the live page does not, run the `deploy-site` job of `release.yml` again. The log of that job names each entry that the build holds back.
- CI is green on the pull request that moves the install text, which includes `tools/repo/readme-fixtures.sh`.
- `https://headwater.tools/releases.json` lists the new engine version, with one target for each archive. The `index` job of `release.yml` reads the live index and compares each `sha256` with the `.sha256` file that the run built. If that job failed, read the one line that it printed. When the line says that the index carries no such release, run the `deploy-site` job again, and then the `index` job. When the line says that a digest differs, do not move the install text. The release is immutable, so report the two digests on an issue.
- For a taxonomy release, the same index lists the version under `headwater/standard`, with the digest that the release notes state. The `deploy-site` job of `release-taxonomy.yml` deploys the site after the release exists, and the `index` job reads the live index. If one of them failed, do what the check above says.
- For a taxonomy release, `gh release view taxonomy/headwater-standard/v<version>` lists `headwater-standard-<version>.zip`, and the release notes state the digest.

Step 8 of the engine release needs the first three checks. Step 4 of the taxonomy release needs the last check. Do them before you move any install text.
