---
id: HW-OBL-0294
status: current
status_since: 2027-01-01
summary: "The four skills and the agent of the plugin are the text of one engine release. A repository that pins another release gets that text. Three routes around it failed in an adopter's live sessions. It reopens when an agent tool loads, in the same session, a skill that a session-start hook wrote."
last_verified: 2027-01-01
title: "The skills and the agent of a plugin are the text of one release and do not follow the pin of a repository"
waiting_on: measurement
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the report of an outside adopter on 17 live Copilot CLI sessions, which this project did not repeat"
relations:
  traces_to:
    - HW-SPEC-harness-support
    - engine/crates/cli/src/harness_plugin.rs
---

# The skills and the agent of a plugin are the text of one release and do not follow the pin of a repository

## Context

`headwater init --harness --plugin <dir>` writes one folder that an agent tool loads in each repository of a person. The folder holds four skills and one agent, and their text is compiled into the engine that writes the folder. The manifest records the version of that engine. One plugin serves every repository, and each repository can pin another engine in `.headwater/taxonomy.yml`. So a repository with a different pin gets the skills of the plugin and not the skills of its own release. This was confirmed on 2027-01-01 at `1af894f9c` by a reading of `harness_plugin.rs` and by a run of engine 0.22.0.

An outside adopter asked for a small plugin that gets its skill text from the pinned engine. The adopter tried three routes in 17 live sessions of the Copilot CLI and reported that none is reliable there:

| Route | What the adopter reported |
|---|---|
| The session-start hook prints the text of the skills | It costs about 10,900 tokens in each session, and a compaction removes it. |
| The prompt hook prints the text of a skill | It depends on a list of keywords. |
| The session-start hook writes the skill files | The tool lists them one session late. |

The adopter also asked for a manifest version that belongs to the plugin and not to the engine. That version has no use while the plugin holds the text of the skills, because each engine release then changes the plugin.

Two parts of the same request are builds of their own, and they remove most of the harm. In [#2986](https://github.com/headwater-ai/headwater/issues/2986), the hooks and the server of the plugin run the engine that the repository pins. In [#2987](https://github.com/headwater-ai/headwater/issues/2987), the session start says that the plugin does not fit the pin.

## Obligation

- **The skills and the agent of the plugin follow the pin of the repository, or a page states that they do not.** No build starts now, because no route that was tried gives the correct skills in the session that needs them.
- **The manifest gets a version of its own when the text of the skills is not in the plugin.** Before that, the version of the engine is the correct one.

A repository that needs the skills of its own release has a route today. It commits the set with `headwater init --harness` and does not enable the plugin.

## Discharge

This record opens as a build when a recorded live session shows one result. In it, a session-start hook writes a skill, and the agent tool lists and loads that skill in the same session. One session of each new release of the Copilot CLI or of Claude Code is enough to test it.

It discharges when the plugin gives each of two repositories with two pins the skills of its own release, in a recorded session. It also discharges when a person rules that the plugin stays the text of one release, and `docs/interfaces/headwater-init.md` says so.
