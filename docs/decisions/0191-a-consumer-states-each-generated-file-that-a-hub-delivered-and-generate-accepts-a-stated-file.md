---
id: HW-DR-0191
status: current
status_since: 2026-12-24
summary: "`delivered` in `.headwater/taxonomy.yml` lists each generated file that a hub wrote and a tool copied into this repository, with the installed package of the hub. `generate` and `generate --check` accept a listed file and name it. A marked file that no entry names is still an error."
last_verified: 2026-12-24
title: "A consumer states each generated file that a hub delivered, and generate accepts a stated file"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - engine/crates/cli/tests/delivered_rule.rs
    - HW-OBL-0038
    - HW-DR-0135
---

# A consumer states each generated file that a hub delivered, and generate accepts a stated file

## Context

A hub generates a rule file from one of its standards with an `agent_rules` projection. The `applyTo` of the file holds no document path, so its text is correct in every repository. A tool of the organization copies the file into each consumer with the same bytes. That tool is not `headwater taxonomy vendor`, which writes nothing outside `.headwater/packages/`.

In the consumer, `headwater check --strict` exits 0. `headwater generate` and `headwater generate --check` both exit 1 with the line "no declaration writes this path". The adopter measured this with engine 0.15.0 on 3 delivered files, and [#2557](https://github.com/headwater-ai/headwater/issues/2557) reports it. `corpus.exclude` does not help, because a rule file is outside the corpus root. The adopter therefore keeps 4 instruction files by hand in the hub.

The rule that fails the file is correct for every other file. A marked file is excused from every document check, so a marker that nothing tests lets a file avoid each check. [HW-OBL-0038](../obligations/0038-a-corpus-that-never-runs-generate-check-has-no-test.md) closed that exemption, and this decision does not open it again.

The owner ruled on 2026-12-24. The record of the run reads: `OWNER (2026-12-24) #2557: 'I accept recommendation': a hub ships rule pages, and the consumer's generate accepts a marked file that a named hub wrote`. The ruling does not say where the name of the hub is written. The marker of a delivered file names no writer.

## Decision

**The consumer vouches for the file, in its own declaration.** A top-level block of `.headwater/taxonomy.yml` lists each delivered file and the package of the hub that wrote it:

```yaml
delivered:
  - path: .github/instructions/python.instructions.md
    by: acme/hub
```

Which files a tool delivered is a fact about the repository and not about its taxonomy. [HW-DR-0186](0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md) put the `descriptor` block in the same file for the same reason. Eight rules hold the statement.

**1. A stated file is accepted.** A marked file at a stated path that no declaration of the repository writes is not an error. `generate` and `generate --check` exit 0 where the stated files are the only such files. Neither run writes, compares or deletes a stated file.

**2. The report names each accepted file and its hub.** Both runs print the path and the `by` value. An acceptance that prints nothing is a pass that nobody can see.

**3. The default does not change.** With no `delivered` block, the engine accepts no such file, and each tree keeps its bytes and its exit status. A marked file that no entry names is still an error, in the run that accepts a stated file.

**4. An entry names one file.** The engine refuses a path that holds a pattern character. A pattern would excuse files that nobody named.

**5. The hub is a package that the tree holds.** `by` names a package that is installed under `.headwater/packages/`. Where no installed package has that name, the run refuses the entry and names the key and the value, as [HW-DR-0135](0135-a-refusal-of-init-check-or-generate-names-the-front-matter-the-directive-or-the-declaration-that-caused-it.md) requires.

**6. The marker is still tested.** The run refuses an entry whose path holds no file, or a file with no generated-file marker. It refuses an entry whose path a declaration of the repository also names, and the line names the kind of that declaration. The engine refuses a block that it cannot read, and the message names the key.

**7. `headwater check` agrees with `generate`.** `generated.marker.unclaimed` does not report a stated file inside the corpus root where the package is installed. Where the package is not installed, both commands report the file.

**8. The block is not a source of the lock.** It changes no digest, and a change to it needs no `headwater taxonomy resolve`. No package changes.

A refused entry is a refusal of the run, so a write run writes no file.

## Consequences

The adopter generates its 4 instruction files in the hub, delivers them, and adds one entry for each file in each consumer. The gate then passes in the consumer and still fails on a marked file that nobody stated.

The engine does not compare a delivered file with what the hub wrote. A person can edit a delivered file by hand and each run still passes. The tool that delivers the file is what finds that difference.

The statement tests less than a declaration does. `by` names an installed package, and the engine does not test that this package wrote the file. An entry can name a marked file inside the corpus root, and no document check then reads that file. The marker and the entry are both necessary, and each accepted file is in the report of each run and in the diff of the declaration. A reviewer of that diff is the test that a file belongs in the block.

Two alternatives were not taken. The first is a hub name in the marker. The file would then vouch for itself, which is the exemption that HW-OBL-0038 closed. The second is a byte comparison with a copy of the file inside the vendored package. That test is stronger, but it needs a hub that carries its generated files inside its package. The adopter delivers them with a tool of its own. The question opens again when an adopter asks the engine to find a changed delivered file.

The consumer does not generate the file from the vendored page. A vendored page is outside each corpus root, and `taxonomy vendor` does not deliver rule files.

An engine at 0.18.0 or earlier ignores the block and reports each delivered file as an error. The first release after 0.18.0 reads the block. A repository that uses the block states an `engine` range that begins at that release.

[The `headwater generate` contract](../interfaces/headwater-generate.md#a-generated-file-that-another-repository-delivered) states the block, the report and each refusal.
