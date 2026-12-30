---
id: HW-PD-0038
status: current
status_since: 2026-12-29
summary: "A finding is a FAIL at any severity when it breaks a clause, main, a check, a sentence of the branch or a user's files. Any other defect is a follow-up, which run-dir.sh files in intake.md. The bar turned 1 of 54 FAIL verdicts into a follow-up."
last_verified: 2026-12-29
title: "A defect below the bar is a follow-up that a script files, and a defect on one of five grounds is a FAIL"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "The owner's ruling of 2026-12-29, quoted in issue #2874, the 137 reports of hw-verify that ended from 2026-12-25 to 2026-12-29 UTC, and the comment of 2026-12-29 on that issue, which classes each FAIL"
relations:
  traces_to:
    - HW-PD-0031
    - HW-PD-0022
    - HW-PD-0004
  governs:
    - to: .claude/agents/hw-verify.md
      verified_revision: sha256:7208aac1dfa3f57b8bc92f5c2ac958cb5f5f908983739e5c199756493e598fc2
    - to: .claude/skills/hw-verification-bar/SKILL.md
      verified_revision: sha256:97bf43548e8126e679708a11f22b6aa63db47fb495a7a77635f2ba67159e8bfb
---

# A defect below the bar is a follow-up that a script files, and a defect on one of five grounds is a FAIL

## Context

[HW-PD-0031](0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md) gives the verifier three verdicts, and `FAIL` is a defect of the branch. It sets no lower limit on that defect. From 2026-12-25 to 2026-12-29, 7 issues had five verifies or more. Together they cost $309 at API rates, of $810 for the 49 issues that merged in those days.

The owner ruled on 2026-12-29 that a `FAIL` needs a severity bar and that a finding below it becomes a follow-up. [Issue #2874](https://github.com/headwater-ai/headwater/issues/2874) quotes the ruling. It expected that the bar would cut the long tail of rounds.

**The measurement does not agree with that expectation.** The reports of those days hold 54 `FAIL` verdicts and 83 `PASS` verdicts, over 58 issues or pull requests. One reader classed each of the 54 by the grounds of this record, and [a comment on the issue](https://github.com/headwater-ai/headwater/issues/2874#issuecomment-8187580514) holds the rows.

| Ground, the first that holds | Of 54 |
|---|---|
| A clause of the Done-when | 12 |
| A behavior that `main` has | 12 |
| A check that is red on the branch and green on `main` | 11 |
| A false sentence of the branch | 18 |
| None, so a follow-up | 1 |

The one follow-up was a first round. None of the 9 verdicts of round 3 or later falls below the bar. A verifier called one finding "low severity", and that finding broke a clause of its issue word for word. So the severity that a verifier writes is not the bar.

The findings that a verifier did set aside had a different problem. It wrote each one in prose, and nothing carried it to the board.

## Decision

**A finding is a `FAIL` on any one of five grounds, at any severity and in any round.** It breaks a clause of the Done-when, or a clause marked met that the branch does not meet. It breaks a behavior that `main` has. It is a check that is red on the branch and green on `main`. It makes a sentence false that the branch adds or changes. Or it harms the user. A command touches what nobody asked it to touch, or it exits 0 on what its contract refuses. The section *A defect below the bar* of `.claude/skills/hw-verification-bar/SKILL.md` lists the grounds as the verifier tests them.

**The issue named three of the five.** The ground of a red check comes from HW-PD-0031. Without it, 9 of the 54 verdicts pass with a red check. The ground of harm is there because a new command has no behavior on `main` to break. None of the 54 needed it.

**When a verifier is in doubt, the verdict is `FAIL`.** A narrow input, a contrived one and a low severity are not reasons to pass. An item in the bar of an adjudication note counts through the clause that it serves. An item that serves none is not a ground. Two findings of HW-PD-0031 stay a `FAIL` with no ground. One is a finding that a veto of the parent names. The other is a surviving mutant that gives a wrong answer that a user can reach.

**Every other defect is a follow-up, and it changes no verdict.** The verifier writes its text, one line for each, under `FOLLOWUPS` in the verdict block. The line says what is wrong, with the path, and it names the reader outside this repository or `none`. Every other surviving mutant stays on the `CASES` line, and it is not a follow-up.

**A script files it, and the product owner rules on it.** The call of `tools/run/run-dir.sh stage` that writes the checkpoint of a verdict appends each follow-up to `intake.md` of the run, once. The loop of a run-lessons pull request writes no checkpoint, so it calls `run-dir.sh followups` for the same result. `headwater-product-owner` rules on that line as on any other line of intake, and it is the one agent that files an issue. A report with no `FOLLOWUPS` line is named on the output of that call, because an absent line is not a line that says `none`.

## Consequences

A small finding outside the promise of an issue costs one line and no round. It reaches the board with the text of the agent that found it. An iteration of `/next` has no run directory unless a person makes one. There no script files the line, and it stays in the verdict. Since 2026-12-30, `/next` makes that directory first, because `tools/run/iterate.sh` reads a checkpoint there. So a script files the line there too.

**The bar does not shorten the long tail.** On the 54 verdicts, it removes 1 first round and no later one. 18 of the 54 are a false sentence and nothing worse, and a repair of text costs a full verify. A cheaper check of a push that changes text alone is a different ruling, and the owner has not given it.

**The bar also raises findings.** At least 2 of the 83 `PASS` verdicts name a false sentence of the branch and do not fail it. Under this record, each one is a `FAIL`. Nobody classed all 83.

**One reader classed the 54.** Six of the classes are a judgment between two grounds, and the comment names them. None of the six is a follow-up under either ground.

**What reopens this record.** Over the next 20 merged issues or more, read the count of follow-ups filed and the count of rounds for each issue. Each finding of a `FAIL` opens with the word of its ground, or with `veto` or `mutant`, so a script can count them. Where the bar files few follow-ups and the rounds do not fall, the bar is not the remedy for the cost. The question then goes back to the owner.
