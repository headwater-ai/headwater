---
id: HW-DR-0128
status: current
status_since: 2026-12-04
summary: "A corpus root in a subfolder writes each agent rule under the top-level harness directory, in a folder named for its path. Every pattern and the source path get that path. A root at the top level writes the same bytes"
last_verified: 2026-12-04
title: "128 — A corpus root in a subfolder writes its agent rules under the harness directory at the top level"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0115
    - HW-DR-0124
  traces_to:
    - HW-SPEC-harness-support
---

# 128 — A corpus root in a subfolder writes its agent rules under the harness directory at the top level

## Context

[HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) writes one rule file for each source document at `.github/instructions/{name}.instructions.md`. [HW-DR-0124](0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md) adds the Claude Code form at `.claude/rules/{name}.md`. Both records assume that the Headwater root is the top level of the repository. An adopter can put the root in a subfolder, such as `ctx/`, with the code beside it.

[#2238](https://github.com/headwater-ai/headwater/issues/2238) reproduced the fault on 2026-12-04. With the root at `ctx/`, both rule files landed at `ctx/.github/instructions/api-design.instructions.md` and `ctx/.claude/rules/api-design.md`. Neither harness reads a rule directory there. Each pattern was relative to `ctx/`, so `src/api/**` matched nothing from the top level, where the file is `ctx/src/api/x.rs`. `generate --check` exited 0, so the integration looked correct.

The two vendors read a subdirectory of their rule directory. GitHub's page for repository instructions, read on 2026-12-04, says that `NAME.instructions.md` files go "within or below the `.github/instructions` directory". It adds "Optionally, create subdirectories of `.github/instructions`". HW-DR-0124 quotes Claude Code: "All `.md` files are discovered recursively". Both harnesses read each pattern from the top level of the repository.

`headwater check --change` already maps the top level to the root. `headwater_vcs::show_prefix` gives the root's path below the top level, as `git rev-parse --show-prefix` prints it. `check --change` removes that prefix from each path of a manifest (#2098). A rule file needs the same prefix in the other direction.

The owner ruled on 2026-12-04, at about 21:00 UTC+10, in a comment on #2238. The ruling chose the nested layout from four options. It said: "A subfolder root writes its rule files at the repository root, under a folder named for its path from the top". It also said: "Each pattern is prefixed with `<sub>/`". It said that "a root at the repository root writes exactly today's bytes". And it said: "The budget check reads the same prefixed plan, so the check and `generate` agree on sizes". The ruling refused two other layouts. The first puts the root into the file stem, such as `ctx-api-design.instructions.md`, and then the roots `a-b/` and `a/b/` write one file. The second is a new projection member that names a prefix. It needs a package change, and it goes stale when the folder moves.

## Decision

**The prefix is the root's `git rev-parse --show-prefix`.** It is empty at the top level. It is also empty outside a work tree and where git does not run. The engine asks git where the lock declares an `agent_rules`. It also asks git where the root holds no `.git` and a directory above the root holds one. Then a root in a subfolder finds its orphans after somebody removes its last declaration. A root at the top level with no rule files pays nothing.

**An output under a rule directory moves to the top level, with the prefix after the directory.** The rule directories are `.github/instructions` and `.claude/rules`. With the prefix `ctx/`, the output `.github/instructions/{name}.instructions.md` writes `.github/instructions/ctx/api-design.instructions.md` at the top level. The output `.claude/rules/{name}.md` writes `.claude/rules/ctx/api-design.md`. Two roots have two different prefixes, so they cannot write one file. An output under no rule directory stays where its declaration puts it, relative to the root, because no harness reads it at the top level.

**Each pattern gets the prefix before the form translates it.** `src/api/**` becomes `ctx/src/api/**`, and `Cargo.toml` becomes `ctx/Cargo.toml`. A prefixed pattern always holds a `/`, so the Claude Code form adds no leading `/`. The Claude Code form escapes a `[` in the prefix as it escapes one in a pattern. A `{` or `\` in the prefix withholds a Claude Code rule, under the rule of HW-DR-0124.

**Note, 2027-01-02.** [HW-DR-0210](0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md) adds one exception. A pattern that opens with `{consumer}/` gets no prefix, because the prefix is a folder of this repository and not of a consumer.

**The body reads from the top level.** The link goes from the directory of the new file to the source under the prefix. The body names the source by its path from the top level, such as `ctx/docs/standards/api-design.md`.

**The budget measures the bytes that the command writes.** The emitter renders the prefixed file, and `projection.budget.exceeded` reads the same measurement. A prefixed rule is longer than the same rule at the top level. A check that measures one form and a write that writes the other disagree, which is the fault that #2111 fixed.

**The plan names each moved file relative to the root**, with one `../` for each directory of the prefix. So the plan, the census and the orphan rule compare paths in one space. The containment guard of a write (#1967) removes exactly that walk from an `agent_rules` path, and it holds the rest of the path. No other kind gets the walk.

**The orphan rule reads both places.** For a root in a subfolder, the census reads the marked files under `<rule dir>/<prefix>` at the top level. It also reads the rule directories under the root. So a file that an earlier engine wrote there is an orphan, and nothing stays behind. A scan skips a subdirectory `<rule dir>/<p>` where `<p>` holds a consumer declaration of its own, because those files belong to that root.

**An empty prefix writes the bytes it wrote before this record.** A root at the top level and a root outside a work tree get no change.

## Consequences

The decision changes where HW-DR-0115 and HW-DR-0124 write and what their patterns hold for a root below the top level. It does not change either form for a root at the top level. No package changes, and no member is added to a declaration.

A copy with no `.git`, such as an unpacked archive, reads as the top level. In that copy, `generate --check` names each rule file under the root as missing. `check --change` has the same limit. The question opens again if an adopter runs `generate --check` outside a work tree.

A root whose corpus root is `.` reads every file under it as a census row, the rule directories included. Such a top-level root reads the files of a root in a subfolder as rows, and so as its own orphans. This record does not change the walk. The repository-wide corpus search of [HW-DR-0127](0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md) is where a fix would start.

The fixture `a_root_in_a_subfolder_writes_each_rule_where_its_harness_reads_it_and_its_patterns_match_from_the_repository_root` in `engine/crates/cli/tests/agent_rules.rs` holds the layout. Other cases beside it hold two roots in one repository and a top-level root beside a nested root. They also hold a leftover file under the root and a removed declaration.
