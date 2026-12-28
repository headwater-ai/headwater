---
id: HW-HOW-wire-headwater-check-into-your-own-workflow
status: current
status_since: 2026-09-23
summary: "A composite action runs headwater check --strict against your own corpus, with the released binary alone: no clone, no Rust toolchain, no cargo."
last_verified: 2026-12-23
title: "Wire headwater check into your own workflow"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-sonnet-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-harness-support
  governs:
    - integrations/headwater-check/**
    - integrations/headwater-upkeep/**
---

# Wire headwater check into your own workflow

**Audience:** an adopter of Headwater, in a repository of their own.

This guide adds a GitHub Actions job to your repository. The job fails a pull request when `headwater check --strict` fails, when a generated file is out of date, or when the lock is. It takes one YAML file and no build.

## Before you start

You need a GitHub Actions runner on Linux x86_64, for example `ubuntu-24.04` or `ubuntu-latest`. The action runs on Linux x86_64 runners alone. On another runner, it stops and names the platform it needed. It does not download a binary that cannot run there.

You need no Rust toolchain and no `cargo` on the runner. The action downloads a release archive, checks its `sha256` sum, and runs the binary inside it. It never builds the engine. The checksum proves that the bytes the action downloaded are the bytes `headwater-ai/headwater` published under that tag. It does not sign or attest the release itself. The `.sha256` file and the archive it names both come from the same release. With `version: latest`, the archive must also match the digest that [the release index](../interfaces/headwater-releases.md) states for it. The site builds that index from the same releases, so the second check adds no second publisher. A compromise of the release process would carry a matching checksum too. Treat the download the way you already treat any other third-party action or binary in your pipeline.

Your workflow needs `permissions: security-events: write` if you want the SARIF report on GitHub's code-scanning page. Without that permission, the upload step fails and says so in the job's log. It does not fail your job by itself. The action still runs the checks. The job's own pass or fail still answers to `strict` and to what your corpus reports, not to the upload.

## Steps

Add one step to a workflow file, for example `.github/workflows/headwater-check.yml`: <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the workflow file is in the repository of the adopter, which is the CI forge integration point -->

```yaml
name: headwater check
on: [push, pull_request]
permissions:
  contents: read
  security-events: write
jobs:
  check:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - uses: headwater-ai/headwater/integrations/headwater-check@v0.21.0
        with:
          root: .
          version: v0.21.0
          strict: "true"
```

The step sets three inputs:

| input | what it sets |
|---|---|
| `root` | The corpus that the action checks, relative to your checkout. |
| `version` | The engine binary that the action downloads and runs against your corpus. The action installs a tag that you name as you name it. `latest` reads the release index at `https://headwater.tools/releases.json`, and it resolves to the newest engine release that has the binary this action needs. It skips a pre-release and a release that has no such binary. When `.headwater/taxonomy.yml` under `root` has an `engine` line, `latest` resolves to the newest such tag that the range admits. When no release is in the range, the job fails and names the range. When the action cannot read the index, the job fails and names the index. A tag that you name needs no index. |
| `strict` | `true` by default. The job fails on an error-severity finding from `headwater check`. It also fails when a committed projection, such as a shelf index or the graph export, disagrees with your corpus and your lock. It also fails when your taxonomy lock is not what your overlay and your vendored packages resolve to. |

The workflow names two refs, and you move them together. `@v0.21.0` names the commit of the YAML and the scripts of the action that your workflow runs. `version: v0.21.0` names the engine binary that the action downloads. The action accepts a `version` that is not its own ref. But each engine release tag also tags the action, so the action at a tag is the one that its engine was released with. Pin the action at the release that you install, and change both refs in one commit.

The action runs three checks, and you add no step of your own for the lock. `headwater check --strict` reads your documents against your lock. `headwater generate --check` compares each committed projection with what your corpus and your lock produce. `headwater taxonomy resolve --check` compares your lock with what your overlay and your vendored packages resolve to. Neither of the first two checks reads the overlay or the packages, so only the third check finds a lock that is out of date. When the lock fails, the job log and the job summary show the message of the engine, which names the source that changed.

Commit `.headwater/overlay.yml` and every package under `.headwater/packages/` together with the lock. The third check resolves the lock again from those files, in the checkout of the job. When they are not in the repository, the check cannot read them, and the job fails with a line that names the missing file. A corpus that commits only the lock fails this check. If your overlay is a block of `.headwater/taxonomy.yml`, there is no overlay file, and you commit `.headwater/taxonomy.yml` in its place ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)).

## Make it cover a merge

`headwater init --git` commits a `-merge` line in `.gitattributes` for each generated file that states a count or a digest. In an adopter's tree, that file is the taxonomy lock. On your machine, git stops a merge that moves such a file. GitHub does not read that attribute. It shows a pull request that moves such a file on both branches as mergeable. Its test merge can hold the edits of both branches in one `-merge` file.

So when you merge with the button on GitHub, this workflow is the only cover. Its `pull_request` run checks the tree of the test merge, and two checks inside the action read the result:

- `headwater taxonomy resolve --check`, inside the action, fails when the merged lock is not what the merged overlay and packages resolve to. That includes a lock conflict that somebody resolved by taking one side.
- `headwater generate --check`, inside the action, fails when a committed projection is not what the merged corpus and lock produce.

`headwater check --strict` does not compare the lock with its sources, so it does not cover the lock by itself.

The run covers the merge only when you set two things in the branch protection or the ruleset of your default branch:

1. Make the `check` job a **required status check**. Without this, GitHub lets you merge while the check is red or has not run.
2. Turn on **require branches to be up to date before merging**. Without this, the result can come from a test merge onto an older base. A change that landed on the base after that merge is not in the tree that the check read.

## Report the upkeep that a pull request owes

A second action writes an upkeep report for each pull request. It needs no model and no assistant, so it works on any harness. Add a second job to your workflow:

```yaml
  upkeep:
    if: github.event_name == 'pull_request'
    runs-on: ubuntu-24.04
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - uses: headwater-ai/headwater/integrations/headwater-upkeep@v0.21.0
        with:
          root: .
          version: v0.21.0
```

The action measures the change from the merge base of the pull request, so the checkout needs the full history. Set `base` to measure from a different revision, which must be an ancestor of `HEAD`. The report goes to the job summary. To post it on the pull request as a comment, set `comment: "true"` and give the job `pull-requests: write`.

The report has four parts:

- **Touched** names each changed document, and each changed file that a document governs.
- **Stale** names each edge that the engine reports as suspect.
- **Owed** lists the findings of `headwater check --change`, by rule and by document.
- **Unmeasured** names what the report did not see, and it is never empty.

The report proposes and never accepts. The action commits nothing, and writes nothing in your checkout. A finding in the report does not fail the job. Use the `check` job above as the gate.

Touched gives each governed file with the document that governs it and the summary of that document. A file that the change deletes or renames is in this part too, with the document that governed it before the change. When the change deletes a document, Touched names each file that the document governed and that is still on the tree. It names the file even if the change did not edit it. It also says whether another document governs that file now. For a file whose path holds a space, it says that this is not measured.

Owed lists each finding that the change caused, on any document, and marks it as new. It also lists the older findings on the documents that the change touched. It counts the other findings and does not list them.

### What the report does not measure

The action reads no prose, so no reader checked a sentence against the change. Unmeasured says so in each report.

An empty Stale part does not mean that nothing is stale. An edge goes suspect only when it records a `verified_revision`.

A file that no `governs` edge names is in Unmeasured, not in Touched. So is each file under a directory that an edge names by its literal path. Add `governs` edges to your documents, and more of each change moves from Unmeasured to Touched.

The report does not measure whether a document governs a changed or deleted file whose path holds a space. `headwater route` reads its task as words split at whitespace, so Unmeasured names that file.

Where a deleted document governed files through a pattern, the engine must list the files that the pattern matches. Engine v0.4.1 and later list them. With an older engine, Unmeasured names the pattern in place of the files.

## How to know it worked

Three runs prove it.

A corpus with nothing wrong passes. The job succeeds. A SARIF file, named `headwater-check.sarif` by default or whatever `sarif-path` names, appears in the job's working directory, and it holds no `error`-level result.

A corpus with something wrong fails. Edit a document's `summary:` front matter, and leave its committed shelf index unregenerated. The job exits non-zero. Open the uploaded SARIF report on your repository's code-scanning page, or the local file when you set `upload-sarif: "false"`. One `error`-level result, under the rule `headwater/projection.stale`, names the path that disagrees with what your corpus and your lock produce. Its message states the remedy: run `headwater generate` and commit the result.

A corpus whose lock is out of date fails. Change `.headwater/overlay.yml`, and do not run `headwater taxonomy resolve`. The job exits non-zero, although `headwater check --strict` and `headwater generate --check` both pass. The job log and the job summary show an `error` line from the engine. The line says that `.headwater/taxonomy.lock` is not what the sources resolve to, and it names the source that changed. The SARIF report holds no result for the lock. To repair the corpus, run `headwater taxonomy resolve`, then `headwater generate`, and commit the result.
