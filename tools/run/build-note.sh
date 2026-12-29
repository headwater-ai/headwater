#!/bin/sh
# The copied parts of a builder's note and of its pull request body.
#
#     sh tools/run/build-note.sh note <issue|none> <scratch>     writes <scratch>/build.md
#     sh tools/run/build-note.sh body <issue|none> <scratch>     writes <scratch>/pr-body.md and <scratch>/pr-title.txt
#
# Run both in the builder's tree, `note` first. A builder typed the commands of
# the gate with their exits, the mutation table and the maintainer's two parts,
# and then typed most of it again into the pull request. In 85 notes of one job
# the maintainer's parts alone were 21.5% of the characters (#2877). A copy
# costs output tokens and carries no judgment, so this script makes it. The
# builder writes what no script can know.
#
# It prints each path that it wrote and exits 0. Exit 1 is a refusal: one line
# on standard error for each cause, and no file written or replaced. Exit 2 is
# a bad argument. It calls no write verb of `gh` and pushes nothing. The caller
# opens the pull request from the two files.
#
# # WHAT THE BUILDER WRITES
#
# `<scratch>/hand.md`, with each section present and not empty:
#
#     # <title, without `Closes #N:`>
#     ## What was built
#     ## Decisive fixture
#     ## Numbers that moved
#     ## Evidence
#     - #N.<k> <evidence, one line>
#     - #N.<k> open: <reason, one line>
#     ## Not checked
#     ## Changelog
#
# `## Evidence` has one line for each clause that `gh-issue.sh clauses` prints,
# for each issue that the pull request closes. For `none` it is free text. A
# heading inside a section is `###` or lower, and a section with another name is
# refused, because nothing would carry its text.
#
# `<scratch>/mutations.tsv`, only for what was broken by hand: `<mutant>` TAB
# `<exit>` TAB `<test that went red, or empty>`. Exit 0 is a survivor.
#
# `<scratch>/trailer.md`, optional: the last lines of the body, for the
# attribution that a harness asks for.
#
# # WHAT IT COPIES
#
# `<scratch>/gate-result.txt`, which the gate script writes and whose format
# that script owns. This one reads the `GATE:` and `HEAD:` lines, the `RUN:` and
# `SAID:` lines, and the logs that the `RUN:` lines name. The mutants come from
# the `mutants.out/outcomes.json` below the `LOGS:` line of `mutants.sh`, and a
# caught one names the tests its log reports as failed. The reason beside a
# survivor is from `<scratch>/survivors.tsv`: `<survivor without :line:column>`
# TAB `<reason>`, one line for one survivor.
#
# `<scratch>/upkeep.md`, which `headwater-maintainer` writes: its report, with
# the parts `### Touched`, `### Stale`, `### Owed` and `### Unmeasured`. A part
# runs to the next of these four names. Touched and Unmeasured are not copied,
# so an answer of the builder goes at the end of Owed. The bold, numbered and
# quoted spellings of older reports are read too. A builder with no Agent tool
# writes the one line `UPKEEP: not run, no Agent tool` there. Stale and Owed go
# in the pull request body in full, and `build.md` links to it: a body cannot
# link to a file on one host, and every reader of `build.md` has the directory.
#
# Everything in an earlier `build.md` from its first `## Follow-up` heading is
# carried over byte for byte, because `hw-iterate` and a resumed session read
# there whether a finding is answered. The rest of the file is written again on
# each run, so an edit above that heading is lost: edit `hand.md`.
#
# # `Closes` OR `Refs`
#
# `body` writes `Closes #N` when every clause of that issue has evidence, and
# `Refs #N` when one is `open:`. The title takes the same word.
#
# # WHAT IT REFUSES
#
# Both verbs refuse a missing or malformed `hand.md`, `mutations.tsv` or
# `gate-result.txt`, a log or a list of mutants that cannot be read, and a gate
# that ran on a commit that is no ancestor of HEAD. `body` also refuses:
#
# - a `build.md` that is not what `note` writes now;
# - a gate that is not `pass`, or a `pre-pr` log that does not open `PRE-PR: ok`;
# - a clause with neither evidence nor `open:`, evidence for a clause that the
#   issue does not have, an issue with no clause, and a clause list that cannot
#   be read, which is never an empty one;
# - `closes`, `fixes`, `resolves` or another form of the three before an issue
#   that the body does not close, in the title or anywhere in the body. GitHub
#   reads the keyword and not the sentence, and `Neither closes #1384` closed it
#   once (HW-OBL-0225, HW-OBL-0227);
# - a `## Changelog` text that `tools/repo/release.py` would not read back whole;
# - no `upkeep.md`, or one with no Stale or no Owed part. PR #1991 merged with
#   neither part and with no line that said so (#1998).
#
# It needs `git`, `python3` and, for `body`, `gh-issue.sh` beside it. The
# program is `build-note.py`: the closing keywords, the parts of the report and
# `outcomes.json` are each a parse that awk makes hard to read.

exec python3 -I "$(dirname "$0")/build-note.py" "$@"
