---
name: hw-verification-bar
description: The adversarial checks a branch of the Headwater build order must survive before it merges, and the review questions behind them, each with the ruling it rests on. Invoke before verifying any branch as hw-verify, and when hw-adjudicate names the attacks for a change or hw-iterate adds one. It says what finds defects that a green suite cannot, and which defects are a `FAIL`.
---

# The verification bar

Resetting a worktree to the branch and running the suite, the linter and the CLI is necessary and nowhere near sufficient: it catches almost nothing the build agent or CI has not already caught. What follows is what does. `hw-iterate` chooses which of these to dispatch, by heading, and the verifier runs them and reports which fired, which held and what it could not check.

Three of these run on every branch without being chosen: *Make the new thing fail*, *Re-derive one number by hand*, and *Suspect your own check first*.

## Make the new thing fail

Break the corpus by hand and confirm the new rule fires with a message naming the offender. A check that fires on no input is indistinguishable from one that does not work. When a change reports fewer findings than before, attack that hardest: a lexical rule can saturate and report zero forever.

## Test a gate in three directions

A real drift must fail it; an ordinary edit elsewhere must not; and a change to a source must make the derived artifact go stale. Only the third separates a derived artifact from a snapshot somebody typed. A gate tested in two directions has been tested in the two that pass.

## Choose the edits yourself

Run the build agent's own decisive scenario with your documents, not the ones its fixtures use. Twice this has found the test narrower than its name.

## Attack a number that did not move

Inject defects into the new material. It is the only way to tell "the new documents are clean" from "the new documents are on a shelf no rule reaches". An injection into a document held under the adoption block proves nothing, because a pending finding does not move the count.

## A new rule gained instances

Check that a new rule gained instances and not only existence, and make the build note predict the number before you run it. A predicted number that matches is evidence; a number read after the fact is a description.

## Run the next component

A correctness root's own suite cannot fail on a defect that lives one component downstream. Run the producer of any file that reads a source the change touched, not only the component that changed.

## Regress with a different regression

Revert the fix and watch a named test go red, with a regression the build agent did not use. This is how you learn that a fix is unheld: revert it and the whole suite stays green. Note when a regression will not compile, which is the strongest result available, because the wrong state is unrepresentable rather than tested for. A regression that leaves the suite green while the branch still behaves is a gap in the tests and not a defect: the verifier names the case on its `CASES` line and does not fail the branch for it ([HW-PD-0031](../../../docs/process/decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md)).

## A defect below the bar

Test each finding against five grounds, in this order, at any severity and in any round ([HW-PD-0038](../../../docs/process/decisions/0038-a-defect-below-the-bar-is-a-follow-up-that-a-script-files-and-a-defect-on-one-of-five-grounds-is-a-fail.md)):

1. `clause #N.k`: it breaks a Done-when clause of the issue, or the pull request marks a clause met that the branch does not meet.
2. `main`: it breaks a behavior that `main` has, or it makes a message or a sentence of `main` false.
3. `check`: a check is red on the branch and green on `main`.
4. `sentence`: a sentence that the branch adds or changes is false, in a document, a page, help text, a message, a record, or the body of the pull request and its changelog.
5. `harm`: a command loses, changes or exposes something of the user that it was not asked to touch, or it exits 0 on what its contract says it refuses.

One ground is enough for a `FAIL`, and the finding opens with the word of the first that holds. **In doubt whether a ground holds, it is a `FAIL`.** "Narrow", "contrived" and "low severity" are not reasons to pass. An item in the bar of an adjudication note counts through the clause it serves. Two findings are a `FAIL` with no ground: one that the parent's veto names, which opens `veto`, and a surviving mutant that gives a wrong answer a user can reach, which opens `mutant`.

A defect on none of the five is a follow-up: one line under `FOLLOWUPS`, with the path and the reader outside this repository or `none`, and no effect on the verdict. File no issue for it, and write no intake line for it yourself. `run-dir.sh` puts the line in `intake.md` when `hw-iterate` records your verdict, and `headwater-product-owner` rules on it there. Every other surviving mutant goes on `CASES` and never here.

## Report cache-hit counts

A byte-identity differential compares verdicts and cannot see a rule that has become permanently unkeyed. Read keyed and not-keyed before and after, and check that the delta is the arithmetic of what was added. A widened rule needs a cache `VERSION` bump, so run `headwater check --strict` warm and cold and compare.

## Re-derive one number by hand

One claimed number, with your own script, naming the denominator. Two agents once reported 32 findings where the parent believed 27, and both were right about a different denominator. A number without its denominator is not a claim. Count occurrences with `grep -o <pattern> | wc -l`: `grep -c` counts lines, and this repository writes one paragraph to a line, so one line can hold many matches.

## Validate with something that is not this system

An external parser, a published schema, a stock validator. A corpus-wide artifact that two branches derive the same wrong way merges clean at exit 0 ([HW-DR-0049](../../../docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md)), so the thing that checks it must not be the thing that wrote it.

## Reproduce a performance claim in the right build

Debug and release differ by an order of magnitude. A claim made in one is reproduced in that one, and a claim about the shipped artifact is reproduced with `--release`.

## The review questions

Is the named value injective over the states that change the verdict: not "is the input named?" but "can two states that must differ produce one key?" Is there an `Option` at a parse boundary destroying the difference between "observed nothing" and "did not observe", where the wrong reading is always the one that returns green? Does an empty arm have a location, a row nobody wrote or a column nobody declared? Does the treatment arm prove the instrument or only the subject? And what would the check print if the thing it protects were absent, because a check that cannot run reads as a check that passed.

## Suspect your own check first

When your check contradicts the build note, suspect your check. Across four runs the verifier was wrong more often than the builder, and the most expensive error was a denominator. The recorded shapes: a GitHub anchor slug derived by the wrong rule, a citation counted from a fixture that is not corpus content, a token that survived `--fix` read as a miss when the rule's table never held it, a stale lock the engine deliberately never reads from source, a comparison whose two sides were resolved together, and a git-dependent suite run over a `git archive` export. Establish the baseline on `main` before reading a branch's number as a regression, and check that a path resolves before you check its fragment.

## A second opinion from a different model

`Agent` takes `model: fable`, which is a different model rather than another instance of the one that wrote and the one that checks. It has found a live defect in three of eight branches. Spend it on a ruling about to merge, a claim you cannot cheaply re-derive where the cost of being wrong is a milestone, and the largest change of a run; never on a routine merge. Give it the repository and not only the artifact, ask it to refute rather than review, tell it that "I could not break this" is a respected answer, and verify its checkable claims before acting on any, because it is confidently wrong in different places and that asymmetry is the whole value.
