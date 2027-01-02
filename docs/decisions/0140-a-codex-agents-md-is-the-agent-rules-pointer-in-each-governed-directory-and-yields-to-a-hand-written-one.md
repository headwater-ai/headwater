---
id: HW-DR-0140
status: current
status_since: 2026-12-07
summary: "An agent_rules output of {dir}/AGENTS.md writes one Codex file in each directory that a source governs, with one pointer entry per source. It yields to a file a person wrote there and reports the path, and it withholds the root"
last_verified: 2026-12-22
title: "140 — A Codex AGENTS.md is the agent rules pointer in each governed directory and yields to a hand-written one"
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
    - HW-SPEC-ai-integration
---

# 140 — A Codex AGENTS.md is the agent rules pointer in each governed directory and yields to a hand-written one

## Context

[HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) writes one rule file for each source document at the GitHub Copilot path. Its Decision says that "a `CLAUDE.md` or an `AGENTS.md` in each directory waits". [HW-DR-0124](0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md) adds the Claude Code form under `.claude/rules/`. In [harness support](../spec/harness-support.md), the scoped-context cell of Codex still names "an `AGENTS.md` in the directory it covers". [#2197](https://github.com/headwater-ai/headwater/issues/2197) asks for that form.

A file in a directory differs from a rule file in three ways. A person can already have written one there. A `governs` pattern names files, and the file names a directory. Many sources can govern one directory, and they share one file.

The owner ruled on 2026-12-07 at about 09:40 UTC+10, in [a comment on #2197](https://github.com/headwater-ai/headwater/issues/2197#issuecomment-7467235753). The owner chose "Skip and report". The comment says: "Headwater generates a per-directory AGENTS.md or CLAUDE.md only where no hand-written file exists at that path." It also says: "Where one exists, it writes nothing and reports the path, so an adopter's file is never touched. No marked-region machinery is built." The questions of the glob and of many sources stay with this record.

The vendor page is [Custom instructions with AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md). It was read on 2026-12-07 (UTC+10). The address `https://developers.openai.com/codex/guides/agents-md` redirects to it. The page shows no date of its own. These are the statements this record rests on, quoted:

- "Codex builds an instruction chain when it starts (once per run; in the TUI this usually means once per launched session)."
- "Starting at the project root (typically the Git root), Codex walks down to your current working directory."
- In each directory it checks "`AGENTS.override.md`, then `AGENTS.md`, then any fallback names in `project_doc_fallback_filenames`. Codex includes at most one file per directory."
- "Files closer to your current directory override earlier guidance because they appear later in the combined prompt."
- Codex "stops adding files once the combined size reaches the limit defined by `project_doc_max_bytes` (32 KiB by default)."

So Codex attaches a file in a directory by the working directory of a session. It does not attach the file when the agent edits a file in that directory. The adjudication of #2197 expected this and did not verify it. This record verifies it against the page above.

## Decision

**The form is Codex `AGENTS.md`, and only that.** An `agent_rules` output of exactly `{dir}/AGENTS.md` writes one file in each directory that a source governs. The placeholder `{dir}` stands for that directory, relative to the root. The engine refuses every other output that holds `{dir}`, and the refusal cites this record. That includes another file name, `{dir}` together with `{name}`, and `{dir}` that is not the whole leading part. An output with neither placeholder is still refused as HW-DR-0115 says.

A per-directory `CLAUDE.md` is out of scope. Claude Code already reads `.claude/rules/` with a `paths` list (HW-DR-0124), which attaches by file and not by directory. A file in each directory would be less precise, and a repository that declared both would load one pointer twice. This opens again when Claude Code stops reading `paths` in `.claude/rules/`. It also opens again when an adopter shows a harness that reads a `CLAUDE.md` in a directory and not `.claude/rules/`.

**Q1. A file that a person wrote is skipped and reported.** Before it writes a per-directory file, the writer reads the type of the entry at the path, and it does not follow a symlink. A regular file that carries the generated-file marker is this engine's file, and the writer writes over it. Anything else at the path is hand-written. That includes a regular file with no marker, a directory, and a symlink, even a dangling one or one to a marked file. The writer writes nothing there. It reports the path with the verdict `Yielded`, and it does not fail the run. `generate --check` does not fail on it either.

This departs on purpose from the general rule of the writer. Elsewhere, an unmarked file at the path of a projection is `Occupied`, and that is an error. The reason the writer gives is that "a projection whose path an authored document holds is a schema defect". For a per-directory `AGENTS.md`, a file that a person wrote is the normal state of a repository and not a defect. Do not "fix" this difference. A marked file that a person edited is still marked, so the writer writes over it as it does every marked file. A hand-written file is never an orphan, because it carries no marker.

A budget can withhold every entry of a directory. The writer then removes a marked file that an earlier run left there, as HW-DR-0115 says. It never removes a symlink, even one to a marked file, and this applies to every form.

**Q2. A pattern maps to the directory before its first wildcard.** The directory of a `governs` pattern is its segments before the first segment that holds `*` or `?`. Those are the two wildcards of the pattern language ([HW-DR-0074](0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)), which reads `[` and `{` as literal. A pattern with no wildcard names one path, and it maps to the parent directory of that path. So `src/api/**` maps to `src/api`, `src/**/*.rs` maps to `src`, and `engine/crates/cli/src/lib.rs` maps to `engine/crates/cli/src`. A source with patterns in several directories gets one entry in the file of each directory.

**Note, 2027-01-02.** [HW-DR-0210](0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md) adds one exception. A pattern that opens with `{consumer}/` and matches nothing here gets no entry, because the entry would make a directory for code that this repository does not hold.

A pattern that maps to the root is withheld and reported, with the reason. Codex reads an `AGENTS.md` at the root in every session, so a pointer there is standing context and not scoped context. That is the load the budget exists to prevent. A source whose every pattern maps to the root gets no entry.

The mapping loses three things:

- **File precision.** The file loads for every file in the directory and below it, not only for the files that the pattern matches. A source that governs one file of a directory loads for all of them.
- **The breadth of `**`.** `src/**/*.rs` lands at `src/`, so it loads for all of `src`.
- **The moment of attachment.** Codex reads the chain once, from the project root down to the working directory of the session. A file in `src/api/` loads only when the session starts in `src/api/` or below it. A session that starts at the root loads none of the files below it, whatever it edits.

Each entry names its own patterns, so a reader can see which files of the directory the source governs. That keeps the first two losses visible, but it does not enforce them.

**Q3. Several sources share one file under the budget of HW-DR-0115.** A directory has one file. It holds one pointer entry for each source, in the derived reading precedence of the sources, which is the order HW-DR-0115 uses. The front matter with the marker and one sentence open the file once, before the entries.

- `per_file` bounds one directory file, with its opening included. The entries of a file are admitted in reading order. The first entry that does not fit is dropped, and so is every entry after it. A later, smaller entry is not admitted into the gap, so a satellite never stays where its nucleus went. Each dropped entry is reported with the figure.
- `aggregate` bounds all directory files of the declaration together. The prune drops entries in the global reading order from the satellite end, as `measure` does for whole files. A file with no entry left is not written.
- The bytes of a directory that Q1 skips still count toward `aggregate`. The plan comes from the census and the graph alone, before the writer reads the disk. If the census reported each hand-written `AGENTS.md`, the plan could free that budget. That is the change that opens this rule again.
- Two sources with one file stem do not collide, because the file is named by its directory. Two declarations that name one path are withheld from both, as HW-DR-0115 says.

The cap of Codex is a different figure. `project_doc_max_bytes` bounds the whole chain from the root to the working directory, and that chain includes the files that people wrote. `per_file` bounds one generated file, and `aggregate` bounds all of them across directories, not along one chain. No check reads the chain. An adopter keeps `per_file` times the depth of the deepest governed directory, plus the root file, below the cap.

**The orphan rule reads a leftover file.** The census walks the work tree from the base, outside the corpus roots, and keeps each marked regular file named `AGENTS.md`. It skips `.git`, symlinks, and a subdirectory that holds a consumer declaration of its own. The orphan rule of the generator reads that list, as it reads the rule directories (#2091). The walk first read every directory of the tree on each run. This record named a large ignored tree, such as `node_modules` or a cargo `target`, as the condition that opens this choice again.

**The walk runs only for a verb that reports orphans, and it lists no directory that git ignores (2026-12-22).** [#2524](https://github.com/headwater-ai/headwater/issues/2524) met the condition above. `headwater check` opened each folder of an ignored build output, and no rule of the check read the result. So `headwater generate` and `headwater conformance` run the walk, and `headwater check` does not. The walk asks git one time for the paths it ignores. It passes over each of them, a directory or a file, so a marked `AGENTS.md` that git ignores is not an orphan. Outside a git work tree, git ignores nothing and the walk reads the whole tree. This record does not take a list of tracked files, because a leftover that nobody added to git is still a leftover.

## Consequences

`headwater explain HW-DR-0140` shows a `constrains` edge to HW-DR-0115. HW-DR-0115 stays in force for the Copilot form, and its body does not change. This record answers its sentence about "an `AGENTS.md` in each directory".

A hand-written `AGENTS.override.md` in a directory replaces the generated `AGENTS.md` there, because Codex reads at most one file in each directory. The engine does not read the override, so the generated file stands and Codex does not load it. A fallback name from `project_doc_fallback_filenames` is read only where `AGENTS.md` is missing, so it does not hide a generated file.

A run of `headwater generate` or `headwater conformance` walks the work tree. On a worktree of this repository on 2026-12-07, `find` counted 743 directories outside `.git`.

This repository declares no `{dir}/AGENTS.md` projection, and its lock does not move. Its top-level `AGENTS.md` is a symlink to the hand-written `CLAUDE.md`, so Q1 would skip it in any case. Whether to dogfood the Codex form here is a separate question for the owner.

The wording follows principle 11 of [the vision and scope](../spec/vision-and-scope.md). A per-directory file is "generated, budgeted, checked for regeneration; its effect on agents is unmeasured".
