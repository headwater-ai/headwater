---
id: HW-DR-0124
status: current
status_since: 2026-12-01
summary: "An agent_rules output under .claude/rules/ writes a Claude Code rule. Its paths list holds the governs patterns, single-quoted and translated to Claude Code's glob. Every other output keeps applyTo"
last_verified: 2026-12-01
title: "124 — A Claude Code rule file is the agent rules pointer under .claude/rules with a translated paths list"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0115
  traces_to:
    - HW-SPEC-harness-support
    - HW-SPEC-vision-and-scope
    - HW-DR-0074
---

# 124 — A Claude Code rule file is the agent rules pointer under .claude/rules with a translated paths list

## Context

[HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) writes one rule file for each source document, at the GitHub Copilot path. It calls that path "the one glob-scoped surface of the three harnesses". Claude Code also reads glob-scoped rules, from `.claude/rules/`. The owner ruled on 2026-12-01, in a comment on [#2026](https://github.com/headwater-ai/headwater/issues/2026): "Claude Code rules". The owner also said that the vendor documentation must confirm the format before a build starts. [#2196](https://github.com/headwater-ai/headwater/issues/2196) is that build.

The vendor page is [Claude Code memory](https://code.claude.com/docs/en/memory). It was read on 2026-12-01 UTC (2026-12-02 in UTC+10), as `https://code.claude.com/docs/en/memory.md`. These are the statements this record rests on, quoted:

- "Place markdown files in your project's `.claude/rules/` directory. … All `.md` files are discovered recursively".
- "Rules can be scoped to specific files using YAML frontmatter with the `paths` field." The example writes `paths:` and a block list of quoted globs.
- "`paths` is the only field Claude Code reads from a rule; any other field is ignored without an error. Claude Code removes the frontmatter before loading the rule into context." The `paths` field "Accepts a YAML list or a comma-separated string".
- "A path-scoped rule loads when Claude uses the Read, Write, or Edit tool on a matching file."
- For project rules, each pattern is relative to "the directory that contains the rule's `.claude` folder".
- "Rules without `paths` frontmatter are loaded at launch". Also: "If the YAML between the markers doesn't parse, Claude Code ignores the frontmatter and loads the rule as if it had no `paths`."
- The table of patterns says that `*.md` matches "`.md` files anywhere under the base directory". It says that `/*.md` matches "`.md` files directly in the base directory, not in subfolders".
- "Glob syntax treats `[` as the start of a bracket expression". "To match a literal `[` in a file name, escape it inside single quotes, as in `'photos \[2024/**'`."
- Braces expand: "use brace expansion to match multiple extensions in one pattern", as in `src/**/*.{ts,tsx}`.
- A path-scoped rule has a size limit for each file of 40,000 characters on a 200K context window.

Two hazards follow from these statements. A file in the Copilot form under `.claude/rules/` has no `paths`, because Claude Code ignores `applyTo`. So it loads in every session. A `paths` item with a plain `*` at its start is a YAML alias, the parse fails, and the rule also loads in every session. Neither hazard gives an error.

The pattern language of a `governs` anchor is not the glob of Claude Code. The language is in `headwater_meta::pattern` ([HW-DR-0074](0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)). In that language, a pattern with no `/` matches at the root only, and `[`, `]`, `{` and `}` are literal.

## Decision

**The directory of the output selects the form.** A harness reads a rule file by its directory, so the form follows the directory. An `agent_rules` output that starts with `.claude/rules/` writes the Claude Code form. Every other output writes the Copilot form of HW-DR-0115, and no declaration that exists changes. A taxonomy that wants both forms declares two `agent_rules` projections, each with its own `output` and its own `budget`.

**The Claude Code form replaces `applyTo` with a `paths` list.** The front matter opens on line 1. It holds `paths:` and one block-list item for each `governs` pattern, in declared order and once each. The `headwater:generated` marker follows as a top-level member, which Claude Code ignores and removes before the rule loads. The body is the pointer of HW-DR-0115, with no change.

**Each item is a single-quoted YAML scalar, and a `'` in a pattern doubles to `''`.** Single quotes, and not double quotes, because the vendor documents the `\[` escape inside single quotes. A quoted item also keeps a `*` at its start from being read as a YAML alias.

**Each pattern is translated so that it matches the paths it matches in Headwater:**

- A pattern with no `/` gets a leading `/`. In Headwater, `Cargo.toml` and `*.toml` match at the root only. Claude Code anchors a pattern at the base directory only when it starts with `/`.
- A `[` becomes `\[`, which is the escape that the vendor documents.
- A pattern that holds `{` or `\` is not translated. The vendor documents no escape for a literal `{` or `\`. So the rule of that source is not written. The plan names the source and the pattern, and the path joins the pruned paths, as a rule that the budget withholds does. A marked copy that an earlier run wrote is then stale under `generate --check`, and a write removes it.

**The budget measures the bytes of the Claude Code file.** The `per_file` and `aggregate` figures of HW-DR-0115 and the rule `projection.budget.exceeded` apply with no change. The package defaults of 600 bytes for each file and 8 KB in aggregate are far below the vendor limit of 40,000 characters.

**The census reads the marked files of `.claude/rules/`** as well as `.github/instructions/`. So a Claude Code rule whose declaration is removed is an orphan that `generate --check` names, as #2091 made it for a Copilot rule.

**The wording follows principle 11 of [the vision and scope](../spec/vision-and-scope.md).** A Claude Code rule file is "generated, budgeted, checked for regeneration; its effect on agents is unmeasured".

## Consequences

HW-DR-0115 stands for the Copilot form, the body, the marker and the budget. Its sentence that calls the Copilot path the one glob-scoped surface is now out of date, and this record constrains it. A change to the Claude Code form is a change to this record before it is a change to `engine/crates/generate/src/agent_rules.rs`.

A source whose `governs` pattern holds `{` or `\` gets no Claude Code rule. No pattern in the Beacon fixture or in this repository holds either character. This record reopens if an adopter reports one, or if the vendor documents an escape for either.

The translation is held against the statements quoted above and not against a live harness. No fixture runs Claude Code. So [harness support](../spec/harness-support.md) records the C2 cell for Claude Code from the vendor page, and leaves it unbound.

An output under a `.claude/rules/` directory that is not at the root, such as `pkg/.claude/rules/{name}.md`, writes the Copilot form. Claude Code reads such a directory relative to `pkg/`, and a `governs` pattern is relative to the root. So neither form is correct there, and this record does not decide that case.

Per-directory `CLAUDE.md` and `AGENTS.md` files are [#2197](https://github.com/headwater-ai/headwater/issues/2197). [#2198](https://github.com/headwater-ai/headwater/issues/2198) declares the projection of rule files for this repository, over every shelf, in this form.
