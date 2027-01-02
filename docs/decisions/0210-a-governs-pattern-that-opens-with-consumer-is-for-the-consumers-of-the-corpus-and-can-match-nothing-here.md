---
id: HW-DR-0210
status: current
status_since: 2027-01-01
summary: "A `governs` target such as `{consumer}/**/*Test.java` is a pattern for the repositories that read a hub. It binds with zero entries where the hub holds no such file, and a rule file states it without the mark. An unmarked pattern that matches nothing stays an error."
last_verified: 2027-01-01
title: "210 — A `governs` pattern that opens with `{consumer}` is for the consumers of the corpus and can match nothing here"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the adjudication and the measurements of #2988"
relations:
  constrains:
    - HW-DR-0074
  governs:
    - engine/crates/graph/src/anchors.rs
    - engine/crates/graph/src/edges.rs
    - engine/crates/generate/src/agent_rules.rs
  traces_to:
    - HW-DR-0191
    - HW-DR-0104
    - HW-DR-0128
    - HW-DR-0140
    - HW-DR-0169
---

# 210 — A `governs` pattern that opens with `{consumer}` is for the consumers of the corpus and can match nothing here

## Context

A hub is a repository that holds the shared documents of an organization. Other repositories, its consumers, take its rule files ([HW-DR-0191](0191-a-consumer-states-each-generated-file-that-a-hub-delivered-and-generate-accepts-a-stated-file.md)). Those rule files govern code that the hub does not hold. A decision on Java tests governs `**/src/test/**`, and a hub of documents has no Java file.

[HW-DR-0074](0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) makes a pattern that matches nothing an error. That error finds a misspelled path. In a hub it also failed the strict run for a correct pattern. `headwater generate` then left the pattern out of the rule file, and its report did not say so ([#2988](https://github.com/headwater-ai/headwater/issues/2988)). The workaround was a set of sample files in the hub, one for each pattern.

On 2027-01-01, with `**/src/test/**` and `**/*Test.java` added to HW-DR-0191, a strict run of this repository exited 1. `generate` exited 0, and the rule file held only the second pattern.

## Decision

**A `code_path` target that opens with `{consumer}/` is a pattern for the consumers of the corpus.** `{consumer}` is the whole first segment, as `{root}` is. The engine takes it off before it reads the pattern. The rest is a pattern from the top of each consumer repository.

    governs:
      - "{consumer}/**/src/test/**"
      - "{consumer}/**/*Test.java"
      - "**/*.py"

**Such a pattern can match nothing here, and then it binds with zero entries.** Where it matches a file here, it governs that file as any pattern does. Outside a git work tree, a marked pattern that opens with `**/` has zero matches and is not an error.

**The mark excuses no other fault.** Each of these stays unresolved, and the message names the rule:

- `{consumer}` with nothing after it, and `{consumer}` in any other place than the first segment.
- An absolute path, and a path that climbs above the repository.
- A wildcard lead that HW-DR-0074 refuses, such as `{consumer}/**` and `{consumer}/*`.
- `{root}` or `{root:<id>}` after the mark, because the root of a hub is not the root of a consumer.
- A region such as `{consumer}/a.rs#name`.

**Only a relation of the `governance` family takes the mark.** On `traces_to` the target stays unresolved, because evidence that is not in the tree is not evidence.

**In a list, the mark belongs to one member.** One unmarked member that matches nothing still unbinds the whole list.

**The identity of the edge is the pattern without the mark**, as it is for a filled `{root}`. So one document that writes `**/x.py` and `{consumer}/**/x.py` gets the report of a repeated triple.

### The digest

**A marked pattern has no digest while it reaches nothing but the document that declares it.** So the edge takes no stamp, and `relation.target.suspect` passes it. The digest of an empty set is a value, and a stamp of that value would go suspect at the first file. When another file matches, the edge has a digest and takes a stamp.

### The rule files

- **A rule file states the pattern without the mark.** It does not get the subfolder prefix of [HW-DR-0128](0128-a-corpus-root-in-a-subfolder-writes-its-agent-rules-under-the-harness-directory-at-the-top-level.md), because that prefix is a folder of the hub. An unmarked pattern keeps the prefix.
- **A page whose patterns are all marked is a source.** The filter of [HW-DR-0169](0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md) chooses it or withholds it as any other page.
- **`{dir}/AGENTS.md` writes no entry for a marked pattern that matches nothing here.** The entry would make a directory in the hub for code that the hub does not hold ([HW-DR-0140](0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md)). A marked file of an earlier run at that path is removed. That file does not count as a match of its own pattern.

### The reports

- `headwater check` names each marked pattern that matched nothing here, in the anchors of its graph report. It is not a finding.
- `headwater generate` names each `governs` target that a rule file leaves out, with the rule file. That is a target that binds nothing, and each member of a list that binds nothing. It is also a target that repeats an earlier one, and the `AGENTS.md` case above. A target gets no such line where the file states the same pattern for another target of the page. The exit status does not change. A page that the filter withholds gives no such line.
- `headwater new` accepts the target ([HW-DR-0104](0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md)) and says that it matches nothing here. `headwater explain` says that the pattern is for the consumers.

### Alternatives refused

- **No error for any pattern that matches nothing.** The corpus then loses the check that finds a misspelled path.
- **A facet or a key on the page.** It hides a misspelled pattern of the hub on the same page.
- **An attribute on the edge, such as `for: consumers`.** It needs a package release and a declaration in each adopter taxonomy. `headwater new --relates` cannot write it, and it covers a whole list.
- **A list in `.headwater/taxonomy.yml`.** It puts the statement in another file than the pattern, and it repeats each pattern.
- **Sample files.** They are the workaround that this record replaces.

## Consequences

- A hub deletes its sample files and marks the patterns that they served.
- An earlier engine reads `{consumer}` as the name of a folder and reports an error. So a hub that uses the mark needs the engine that first reads it.
- No rule can say that a marked pattern is misspelled. The note of `headwater check` is the one place that shows it to an author.
- `{consumer}/<path>` where `<path>` is the page itself is still `relation.target.is_source`, because the identity has no mark.
- In a subfolder root, a marked and an unmarked spelling of one pattern are two different patterns for a harness. They are still one identity, so the second edge is the repeated triple, and its pattern is not in the rule file. `headwater generate` names that pattern. One list can hold both spellings.
- A `graph_export` writes the pattern without the mark, so a reader of the export cannot tell the two apart. Reopen this when a reader needs it.
