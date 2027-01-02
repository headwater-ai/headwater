---
id: HW-DR-0188
status: current
status_since: 2026-12-23
summary: "`harness_policy` in `.headwater/taxonomy.yml` names one policy file of the adopter. `init --harness` writes the path into the `headwater-orient` skill, and `--check` holds that reference. The engine never opens the file, so a missing file passes."
last_verified: 2026-12-24
title: "The consumer declaration names one policy file, and the harness step writes its path and never opens it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0185
    - engine/crates/cli/tests/init_harness_for.rs
---

# The consumer declaration names one policy file, and the harness step writes its path and never opens it

## Context

`headwater init --harness` writes the skills that an agent harness reads. The text of each file is compiled into the binary, so every repository gets the same bytes from one release. [The contract of the verb](../interfaces/headwater-init.md#the-harness-step) said so in one sentence: a release of the binary and its set are one version.

The `headwater-orient` skill tells a session what to do when a task asks for a change that a governing document rules out. The session names the document, makes the change, and says in its final answer that the change departs from the document. That is the default, and a repository can have a stricter rule. One adopter requires that such a change also corrects the governing document. The adopter had no place to state that rule where the skill could point at it. An edit of the installed skill is not such a place: the step refuses an edited file, and `--check` fails on it.

[#2612](https://github.com/headwater-ai/headwater/issues/2612) reports the result. The adopter measured that a session corrected the specification in 0 of 3 runs with the harness alone. It measured 3 of 3 with one paragraph of its own and one skill of its own. This record did not repeat that measurement, and the decision does not depend on the two counts.

[HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) is the precedent for a new key of the declaration that carries a promise. The `harness` key selects one agent tool, and it got no record. It selects which paths the step writes, and it changes no byte of a file. This key changes the bytes of one file. So the sentence of the contract above is true only with a condition.

## Decision

**`harness_policy` in `.headwater/taxonomy.yml` names one policy file of the adopter.** It is one top-level line, and its value is the path of the file from the repository root, with `/` between its parts. `init --harness` and `init --harness --check` read the line, and no other verb reads it. Two alternatives were refused:

- **A member of the `harness` key.** That key is one scalar, and its reader refuses a mapping. A mapping there breaks every declaration that already has the line.
- **A key that starts with `x-`.** [HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) promises that the engine never reads such a key.

**The step writes the path into the `headwater-orient` skill and into no other file.** Each copy of that skill gets one paragraph in the two places that say what a departure owes. The paragraph gives the path, and it tells the session to read that file before it decides what a departure from a governing document owes. The text with the paragraphs removed is the compiled text, byte for byte. A repository with no line gets the compiled text. The agent plugin is one text for every repository, so it holds no reference.

**The engine never opens the file.** It does not read the content, and it does not test that the file exists. So the bytes of the set are a function of the binary and of one line of the declaration, and of nothing else. Two alternatives were refused:

- **The step copies the content into the skill.** Each edit of the policy then makes the installed set stale, and the policy has two copies that can differ.
- **The step refuses a path with no file.** The check of a harness set then depends on a file outside the set. A session that finds no file at the path reports that, and the step does not.

**`--check` holds the reference.** With the line, a copy of the skill without the paragraph fails `--check`. Without this rule, a run of the step on a branch that lost the line removes the reference, and nothing reports it.

**A value that the step cannot read is refused, and never read as no policy.** The step refuses an empty value, a list, a mapping, an absolute path and a path with a `..` part. It also refuses a backtick, a line break and each other control character. The path goes into a code span of a skill, and a session opens it from the repository root. Each refused value breaks one of those two uses. [#2661](https://github.com/headwater-ai/headwater/issues/2661) added four values that break the second use. They are a value of spaces alone, a path under a home folder, a URL and a folder. A folder is a value whose last part is empty or is `.`. [#2683](https://github.com/headwater-ai/headwater/issues/2683) added two more. They are a value with a space in front or behind, and a path that a shell variable opens, such as `$HOME/policy.md`. The step refuses the space and does not remove it. [#2758](https://github.com/headwater-ai/headwater/issues/2758) added the variable of Windows, `%NAME%`, at the start of the value. A value that is this variable alone is refused too, because the second `%` closes the name. The step applies each of these tests to the text of the value. The rule above stands, so the step tests nothing on the disk, and the value `docs` passes where `docs` is a folder. A path that leads through a symlink to a file outside the repository passes too.

**What opens this again.** The name of the key opens only before the first release that carries it. After that release, an adopter has the line in a declaration. The rule that the engine never opens the file opens when an adopter shows a missing policy file that no session reported. A second file is a new decision. So is a way to name a skill of the adopter as the step after `headwater-orient`. [#2612](https://github.com/headwater-ai/headwater/issues/2612) excludes both.

## Consequences

- The sentence "a release of the binary and its set are one version" has one condition. [The contract](../interfaces/headwater-init.md#the-policy-file-of-the-adopter) states it.
- An adopter can change the content of the policy file at any time, and no installed file moves.
- A declaration that names a missing file passes `--check`. This is the stated limit of the decision.
- A copy that the step wrote for another value of the line, or for no line, is the step's own. The step writes over it, and `--check` names it until then.
- The step finds the two places by the text of the shipped skill. A unit test in `engine/crates/cli/src/harness.rs` fails when an edit of that skill removes one of the places.
- An engine before the release that added the key ignores the line and writes the compiled text. The `engine` range of the declaration is the guard.
- The engine reads nine top-level keys of the declaration, and [Consuming](../spec/distribution-and-federation.md#consuming) lists the six that a corpus can add beside `taxonomy`, `corpus` and `engine`.

**Amended 2026-12-28: the `harness` line changes the bytes of one file too.** Under `harness: copilot-cli`, the maintainer agent has no `effort` line ([#2553](https://github.com/headwater-ai/headwater/issues/2553), [HW-DR-0192](0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md)). So read four sentences of this record with that limit:

- The `harness` key "changes no byte of a file": it changes the agent under that one value.
- "A repository with no line gets the compiled text": this is true of the `headwater-orient` skill.
- "One line of the declaration, and of nothing else": the bytes of the set are a function of the binary and of two lines.
- "Has one condition": the sentence has two conditions, and [the contract](../interfaces/headwater-init.md#the-harness-step) states both.

The step still opens no policy file.

**Amended 2027-01-02: the default now corrects the document.** The Context says that the session makes the change, and "says in its final answer that the change departs from the document". It calls that the default. Read those sentences as true of each release up to v0.23.0. The owner asked for the change on 2027-01-02 ([#3012](https://github.com/headwater-ai/headwater/issues/3012)). The `headwater-orient` skill now tells a session to correct each sentence that its change made false, in the same change. It keeps the text of a decision record, and the session says that a new decision has to supersede that record. So the adopter of the Context gets its rule without a policy file. The key and each rule of the Decision stay, because a repository can still have a different policy.
