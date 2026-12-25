#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The wait of the required check `headwater check (advisory)` (#2680).
#
#     GH_TOKEN=<token> sh tools/ci/verdict-wait.sh '<key>=<job name>'...
#
# The job that carries the required name starts with the run and has no
# `needs:`. A job that waits in `needs:` has no check run until the jobs it
# needs end, and until then the one check run of that name on the commit is
# the skipped one of the `pull_request` run, which GitHub reads as a success.
# So the job starts at once, its check run is pending from the first seconds
# of the run, and this script does the waiting (HW-PD-0037).
#
# Each argument names one job that holds a step of the check: its key in
# `.github/workflows/ci.yml`, an `=`, and its `name:`, which is how the jobs
# API of GitHub names it. The script reads the jobs of this attempt of this
# run until one of these holds:
#
#   - each named job is `completed`;
#   - one named job is `completed` with a conclusion that is not `success`,
#     so the verdict is already red and more waiting cannot change it;
#   - the limit of `VERDICT_WAIT_SECONDS` has passed (default 6000);
#   - `VERDICT_FETCH_FAILURES` reads in a row failed (default 5).
#
# It then runs `tools/ci/verdict.sh` beside it with `NEEDS` set to one member
# for each named job that completed, and with each key as an argument. That
# script decides, and its exit status is the exit status here. So a job that
# never completed has no member and is red there, and so is a read that never
# worked. This script decides no exit status of its own but one: an argument
# that is not `<key>=<job name>`, or no argument, exits 1.
#
# Two jobs of the run with one name count as one job that completed only when
# each did, and that ended in `success` only when each did.
#
# `VERDICT_JOBS_CMD` replaces the read of the jobs API with a shell command
# that prints the same JSON, and `VERDICT_POLL_SECONDS` is the pause between
# two reads (default 30). `tools/ci/verdict-fixtures.sh` sets both, and the
# workflow sets neither: `tools/ci/merge-gate-fixtures.sh` refuses a verdict
# step whose `env` holds more than `GH_TOKEN`. It needs `python3`, and `gh`
# for the read. It writes no file.

here=$(cd "$(dirname "$0")" && pwd)

exec python3 -c '
import json, os, subprocess, sys, time

verdict = sys.argv[1]
pairs = []
for arg in sys.argv[2:]:
    key, eq, name = arg.partition("=")
    if not key or not eq or not name:
        print("verdict-wait: the argument `%s` is not `<key>=<job name>`, so nothing says which job it names, and the check is red" % arg)
        sys.exit(1)
    pairs.append((key, name))
if not pairs:
    print("verdict-wait: no job is named as an argument, so nothing says which jobs hold a step of the check, and the check is red")
    sys.exit(1)

def number(var, default):
    try:
        return float(os.environ.get(var, ""))
    except ValueError:
        return default

limit = number("VERDICT_WAIT_SECONDS", 6000)
pause = number("VERDICT_POLL_SECONDS", 30)
allowed = int(number("VERDICT_FETCH_FAILURES", 5))
command = os.environ.get("VERDICT_JOBS_CMD") or (
    "gh api \"repos/%s/actions/runs/%s/attempts/%s/jobs?per_page=100\""
    % (os.environ.get("GITHUB_REPOSITORY", ""), os.environ.get("GITHUB_RUN_ID", ""), os.environ.get("GITHUB_RUN_ATTEMPT", "1"))
)

def read():
    got = subprocess.run(command, shell=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    if got.returncode != 0:
        return None
    try:
        jobs = json.loads(got.stdout)["jobs"]
    except (ValueError, KeyError, TypeError):
        return None
    return jobs if isinstance(jobs, list) else None

def results(jobs):
    done = {}
    for key, name in pairs:
        mine = [j for j in jobs if isinstance(j, dict) and j.get("name") == name]
        if not mine or any(j.get("status") != "completed" for j in mine):
            continue
        ends = [j.get("conclusion") for j in mine]
        bad = [c for c in ends if c != "success"]
        done[key] = (bad[0] if isinstance(bad[0], str) else "no conclusion") if bad else "success"
    return done

start = time.monotonic()
done = {}
failures = 0
reads = 0
while True:
    jobs = read()
    reads += 1
    if jobs is None:
        failures += 1
        if failures >= allowed:
            print("verdict-wait: %d reads of the jobs of this run failed in a row, so the wait stops with what the last good read gave" % failures)
            break
    else:
        failures = 0
        done = results(jobs)
        red = sorted(k for k in done if done[k] != "success")
        if red:
            print("verdict-wait: the job `%s` ended in `%s`, so the wait stops at read %d" % (red[0], done[red[0]], reads))
            break
        if len(done) == len(set(k for k, _ in pairs)):
            print("verdict-wait: each of %d jobs completed, at read %d" % (len(done), reads))
            break
    if time.monotonic() - start >= limit:
        waiting = sorted(set(k for k, _ in pairs if k not in done))
        print("verdict-wait: the limit of %d s passed and these jobs did not complete: %s" % (limit, ", ".join(waiting)))
        break
    time.sleep(pause)

sys.stdout.flush()
env = dict(os.environ)
env["NEEDS"] = json.dumps(dict((k, {"result": done[k]}) for k in done))
os.execvpe("sh", ["sh", verdict] + [k for k, _ in pairs], env)
' "$here/verdict.sh" "$@"
