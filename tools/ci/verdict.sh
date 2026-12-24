#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The verdict of the required check `headwater check (advisory)` (#2680).
#
#     NEEDS='<toJSON(needs)>' sh tools/ci/verdict.sh <job>...
#
# The steps of that check run in more than one job of
# `.github/workflows/ci.yml`, and the ruleset requires one name. The job that
# carries the name runs this script and nothing else. It reads `NEEDS`, which
# the workflow sets to `${{ toJSON(needs) }}`: one object, with one member for
# each job the verdict job needs, and each member holds a `result`. Each
# argument is the key of a job that holds a step of the check.
#
# It exits 0 only when all of these hold:
#
#   - `NEEDS` is an object with at least one member;
#   - the `result` of every member is the literal `success`;
#   - at least one job is named as an argument, and `NEEDS` has a member for
#     each one.
#
# `failure`, `cancelled` and `skipped` are each red, and so is every other
# value. A skipped job is red because GitHub reads a skipped required check
# as a success, so a verdict that passed one would pass a job that ran no
# step (HW-PD-0037). A job that is named and has no member is red because the
# verdict job then did not wait for it: somebody took it out of `needs`, and
# its steps can fail under a green check.
#
# A `NEEDS` that is unset, empty, not JSON, not an object or an object with no
# member is red too, because a verdict that cannot read its jobs must not be
# green. So is a run with no `python3`: the shell then exits 127.
#
# It prints one line for each job, and one last line that says what it
# decided. It writes no file. Which jobs the verdict job must need is not
# decided here: `tools/ci/merge-gate-fixtures.sh` holds that against the
# workflow, and it holds the arguments of this script against the same list.
# `tools/ci/verdict-fixtures.sh` holds each sentence above.

exec python3 -c '
import json, os, sys

named = sys.argv[1:]
raw = os.environ.get("NEEDS", "")
try:
    needs = json.loads(raw)
except ValueError:
    needs = None
if not isinstance(needs, dict) or not needs:
    print("verdict: NEEDS is not a JSON object with a member for each job, so no result can be read, and the check is red")
    sys.exit(1)
if not named:
    print("verdict: no job is named as an argument, so nothing says which jobs hold a step of the check, and the check is red")
    sys.exit(1)
red = []
for job in sorted(needs):
    entry = needs[job]
    result = entry.get("result") if isinstance(entry, dict) else None
    shown = result if isinstance(result, str) else "no result"
    print("verdict: the job `%s` ended in `%s`" % (job, shown))
    if result != "success":
        red.append(job)
absent = sorted(set(job for job in named if job not in needs))
for job in absent:
    print("verdict: the job `%s` holds a step of the check and has no member in NEEDS, so this job did not wait for it" % job)
if red or absent:
    said = []
    if red:
        said.append("%d of %d jobs did not end in `success`: %s" % (len(red), len(needs), ", ".join(red)))
    if absent:
        said.append("%d named jobs were not waited for: %s" % (len(absent), ", ".join(absent)))
    print("verdict: red, because " + " and ".join(said))
    sys.exit(1)
print("verdict: green, each of %d jobs ended in `success`" % len(needs))
' "$@"
