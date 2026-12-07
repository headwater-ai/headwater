---
id: HW-DR-0141
status: current
status_since: 2026-12-07
summary: "The readers follow every symbolic link on the literal part of a corpus root, a shelf path or a projection output. They refuse a path that leads out of the repository through a link. A dangling link is judged by its text, and a loop is refused. The owner ruled it on 2026-12-07."
last_verified: 2026-12-07
title: "141 — A configured path is judged by where its symbolic links lead, and one that leads out of the repository is refused"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0084
  governs:
    - engine/crates/resolve/src/containment.rs
  traces_to:
    - HW-SPEC-taxonomy-model
    - HW-SPEC-distribution-and-federation
---

# 141 — A configured path is judged by where its symbolic links lead, and one that leads out of the repository is refused

## Context

[HW-DR-0084](0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md) clause 2 refuses a declared path that leaves the repository by `..` or by an absolute path. [#1967](https://github.com/headwater-ai/headwater/issues/1967) holds every declared path to that rule: a corpus root, a shelf path and a projection output. The test is `escapes` in `engine/crates/resolve/src/containment.rs`, and it reads the text of the path. It opens no file.

So a path that is clean as written can still lead out of the repository. A shelf path `docs/probes/**` passes the test when `docs/probes` is a symbolic link to a directory outside the repository. `headwater new` then writes the new document through the link, outside the repository. The census walks a linked corpus root wherever it leads. No record stated whether this was the intended behavior. [#2037](https://github.com/headwater-ai/headwater/issues/2037) asked for the choice.

## Decision

**The readers of a configured path follow every symbolic link on it, and they refuse a path that leads out of the repository.** The owner ruled "Resolve and refuse" on #2037 on 2026-12-07. The reason is to stop reads and writes outside the repository through a path that the repository declares.

`leads_out` in `engine/crates/resolve/src/containment.rs` is the one test. It runs after `escapes`, and only on a path that `escapes` passes. It reads the literal part of the path, which is the segments before the first segment that holds `*`, `?`, `[` or `{`. It follows each link on that part with `physical`, which the census used for a typed path before this record. Three readers call it, and each one has the repository root:

- The consumer declaration refuses a corpus root that leads out. `taxonomy resolve`, `check` and every verb that opens a session read the declaration.
- The lock reader, `headwater_lock::at`, refuses a shelf path or a projection output that leads out. Every verb that loads a tree reads the lock through it, so `new`, `generate` and `export` refuse before they write. A link made after the lock was written reaches this reader.
- `taxonomy resolve` runs the same walk over the resolved taxonomy before it writes a lock. So it writes no lock that the next verb refuses, and `taxonomy resolve --check` exits 1 too.

The refusal names the key, the path as declared, the link as a path relative to the repository root, and the text of the link. It never prints a canonical path, so no `\\?\` prefix reaches a message or git on Windows ([HW-OBL-0275](../obligations/0275-tests-that-fail-on-windows-are-ignored-by-class-and-each-class-names-a-path-defect-to-fix.md)).

**A link whose target is missing is judged by its text.** This is the rule that the census applies to a typed path ([#1367](https://github.com/headwater-ai/headwater/issues/1367)), so the census and the readers give one answer.

| case | answer |
|---|---|
| a link whose target exists outside the repository | refused |
| a link whose target is missing, and whose text leads outside | refused |
| a link whose target is missing, and whose text leads inside | passes |
| a loop of links, a chain of more than 40 links, or a link that cannot be read | refused, and the message says that the link cannot be followed |
| no link on the path, and nothing on disk at it | the answer of `escapes` stands |
| a repository root that cannot be made canonical | the answer of `escapes` stands |

A dangling link that leads out is refused because the text of the link is in the repository. If it passed, a later `mkdir` outside the repository would move the writes of `new` outside with no change to the repository.

**The cost is small.** Each call makes the repository root canonical once. It reads `symlink_metadata` once for each literal segment, and `read_link` once for each link. A path that stays inside costs one walk. On this repository the literal part of a configured path is one to three segments long.

**The precedents.** Publication already judges a `contents` path by where it resolves, and not by its text ([distribution and federation](../spec/distribution-and-federation.md)). `walk::within` in the census follows each link on a typed path ([#1249](https://github.com/headwater-ai/headwater/issues/1249), #1367). The `outside_root` reader of `headwater check` refuses every link, which is stricter.

## Consequences

**The fixed paths are out of scope.** `.headwater/` and `.headwater/taxonomy.lock` are fixed paths, and no declaration configures them. This record does not follow a link at either one. The question opens again when an adopter links `.headwater/` out of the repository and reports a write there.

**Three tests are unchanged.** The lexical guards of the writers in `generate` and `scaffold` stay as second guards behind the readers. A path that `agent_rules` computes for each governed directory is out of scope. Anchor resolution stays lexical ([HW-OBL-0061](../obligations/0061-an-anchor-resolver-normalizes-and-nothing-states-how.md)).

**The census keeps its linked corpus root.** `walk::within` still follows a corpus root that is a link. The declaration now refuses a root that leads out, so a linked root that reaches the walk leads to a directory inside the repository.

**The other on-disk tests keep their rules.** [HW-OBL-0267](../obligations/0267-three-lexical-containment-tests-give-three-verdicts-and-folding-them-is-unrecorded.md) records three lexical tests that give three verdicts, and this record changes none of them. `import::contained` reads the `at` path of an import and of a harvest, and it passes a dangling link that leads out. That is a different answer from the table above, and it is left for a later change under HW-OBL-0267. The `outside_root` reader in the census keeps its own rule, because it refuses every link.

**#1738 is a different question.** It asks how a document that governs a path is found through a link. This record is about containment only.
