---
id: HW-DR-0118
status: current
status_since: 2026-11-29
summary: "headwater new writes drafted_by from --drafted-by or, inside a git work tree, from git config user.name, and writes nothing otherwise. The asserted row of the warrant table recommends drafted_by and activity, and it requires only the sources of the content. The MCP new tool writes no drafted_by."
last_verified: 2026-11-29
title: "118 — headwater new records drafted_by from an override or the git identity, and the asserted row recommends it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-OBL-0274
    - HW-SPEC-authoring-and-lifecycle
  governs:
    - engine/crates/scaffold/src/write.rs
---

# 118 — headwater new records drafted_by from an override or the git identity, and the asserted row recommends it

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) required `drafted_by`, `activity` and the sources of the content on every document at `warrant: asserted`. `headwater new` writes every new `asserted` document, and it wrote `warrant: asserted` and no other member of the block. So each scaffolded document was incomplete by the specification on the day it was born, and no rule read the row. [HW-OBL-0274](../obligations/0274-the-asserted-row-requires-drafted-by-and-activity-and-the-scaffolder-knows-neither.md) put three answers to the owner: an option, the git identity of the caller, or a relaxed row.

The owner ruled on 2026-11-29, in [#2153](https://github.com/headwater-ai/headwater/issues/2153): "All three - relax the spec row, but also have it automatically pull in the git identity going forward, with a drafted-by override option." <!-- headwater allow=language.controlled.not_met scope=block until=2027-12-31 reason=accepted_deviation note=quoting the owner word for word -->

## Decision

**The `asserted` row recommends `drafted_by` and `activity`, and it requires only the sources that produced the content.** The warrant table has a Recommends column for this. The rows for `accepted`, `regenerated` and `transcribed` keep what they require. No rule reads the recommended members.

**`headwater new` writes `drafted_by` from the git identity of the root by default.** The value is what `git config --get user.name` prints, trimmed. The verb first tests that the root is inside a git work tree, because outside one `git config` still reads the global configuration of the caller. Outside a work tree, or with no name set, the verb writes no `drafted_by` and exits 0.

**`--drafted-by <who>` writes `<who>` in place of the git identity.** The verb refuses an empty value and a value with a control character, and it writes nothing then. An agent passes its own model identifier, exactly as its harness states it, such as `claude-opus-5-5`. The shipped authoring skill and the write hook tell the agent to, because the default would record the person whose checkout the agent runs in. A person passes nothing.

Three points that the ruling left open are settled here:

1. **The identity probe lives in `headwater-vcs`,** the one crate of the workspace that runs a version control command. The CLI resolves the value and passes it to the scaffolder on the request. The scaffolder runs no process for it, so one request still writes the same bytes.
2. **The `new` tool of the MCP server writes no `drafted_by`.** Its caller is always a client agent. So the git default would record a person as the drafter of an agent's document, and point 3 of the ruling exists to stop that. The tool declares a kind, a title and relations, and [Q7](../spec/decisions.md#q7--scope-of-the-mcp-surface) fixed that write class. This opens again when a change to the write class adds a `drafted_by` argument to the tool.
3. **The report names the origin of the value.** `headwater new` prints `drafted_by — --drafted-by` or `drafted_by — git config user.name`, beside the origin of each field. It prints nothing when it wrote no value. The member is not a front-matter field, so the assisted fraction does not count it.

The verb writes no `activity` and no `agency`. It knows only that it scaffolds, and that value is wrong as soon as an author writes the body. The 172 documents at `asserted` that carry no `drafted_by` stay as they are.

## Consequences

A document that `headwater new` writes inside a git work tree with a name now names its drafter. It meets the row as the specification states it. HW-OBL-0274 is discharged, because the row now states only what the scaffolder can write.

The value depends on the git configuration of the caller. So a test that runs the verb inside a temporary repository shuts out that configuration. `engine/crates/cli/tests/new_drafted_by.rs` sets `HOME`, `GIT_CONFIG_GLOBAL` and `GIT_CONFIG_NOSYSTEM` for each case. The tutorial driver sets `GIT_CONFIG_NOSYSTEM`, and its `HOME` is a scratch directory that holds no name.

The tutorial installs a released engine, and the release before this change writes no `drafted_by`. So the page says nothing about the member until the next release. A reader with a global `user.name` then sees a `drafted_by` line that the sample output at step 8 does not print. The release that ships this change moves the page.
