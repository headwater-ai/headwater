#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/verdict.sh` and `tools/ci/verdict-wait.sh`, the two
# scripts of the job that carries the required check name
# `headwater check (advisory)` (#2680).
#
#     sh tools/ci/verdict-fixtures.sh
#
# The verdict is green for one input shape and red for every other, so most
# cases below are the red ones. The decisive case is a job whose result is
# `skipped`: GitHub reads a skipped required check as a success, and a verdict
# that did the same would pass a pull request whose site steps never ran.
#
# The second way to a green check over a red step is a job that the verdict
# job does not wait for, so the verdict also takes the keys of the jobs that
# hold a step, and a key with no member in `NEEDS` is red.
#
# The last groups hold `tools/ci/verdict-wait.sh`, which the job runs. It
# reads the jobs of the run until each named job completed, and then runs the
# verdict. The decisive case there is a job that has not completed yet: the
# wait reads again, and it does not hand the verdict a green half.
#
# It needs `python3`, which the verdict itself needs, and `mktemp`, and it
# writes only under a temporary directory.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/ci/verdict.sh"

[ -f "$tool" ] || {
  printf 'no verdict at %s, so no case below can run.\n' "$tool" >&2
  exit 1
}

wait_tool="$root/tools/ci/verdict-wait.sh"
[ -f "$wait_tool" ] || {
  printf 'no wait at %s, so no case of it below can run.\n' "$wait_tool" >&2
  exit 1
}

scratch=$(mktemp -d "${TMPDIR:-/tmp}/verdict-fixtures.XXXXXX") || exit 1
trap 'rm -rf "$scratch"' EXIT
# Under dash an EXIT trap does not run on a signal, so INT and TERM exit, and
# the EXIT trap then removes the directory.
trap 'exit 130' INT
trap 'exit 143' TERM

passed=0
failed=0

same() {
  if [ "$2" = "$3" ]; then
    passed=$((passed + 1))
    printf '  ok   %s\n' "$1"
  else
    failed=$((failed + 1))
    printf '  FAIL %s\n       expected `%s`, got `%s`\n' "$1" "$2" "$3"
  fi
}

said() {
  case $log in
    *"$2"*) same "$1" yes yes ;;
    *) same "$1" "a line that holds: $2" "$log" ;;
  esac
}

# `verdict <NEEDS> [<job>...]` runs the verdict with that `NEEDS` and those
# arguments, and sets `log` to what it printed and `status` to its exit
# status. With no <job> it names the one job `a`, which every case of the
# first four groups has.
verdict() {
  needs=$1
  shift
  [ "$#" -gt 0 ] || set -- a
  log=$(NEEDS=$needs sh "$tool" "$@" 2>&1)
  status=$?
}

printf '# the decisive case\n'
verdict '{"a":{"result":"success","outputs":{}},"b":{"result":"skipped","outputs":{}}}'
same 'a job that was skipped is red' 1 "$status"
said '  and the verdict names the result of that job' 'the job `b` ended in `skipped`'
said '  and it counts the red job against all of them' 'red, because 1 of 2 jobs did not end in `success`: b'

printf '# each result that is not success\n'
for result in failure cancelled; do
  verdict "{\"a\":{\"result\":\"success\"},\"b\":{\"result\":\"$result\"}}"
  same "a job that ended in $result is red" 1 "$status"
  said "  and the verdict names the result $result" "the job \`b\` ended in \`$result\`"
done
verdict '{"a":{"result":"failure"},"b":{"result":"success"}}'
same 'the first job red and the second green is red' 1 "$status"
verdict '{"a":{"result":"skipped"},"b":{"result":"cancelled"},"c":{"result":"success"}}'
same 'two red jobs are red' 1 "$status"
said '  and the verdict names both' 'red, because 2 of 3 jobs did not end in `success`: a, b'
verdict '{"a":{"result":"Success"}}'
same 'a result that differs from success by case is red' 1 "$status"
verdict '{"a":{"result":"success "}}'
same 'a result with a trailing space is red' 1 "$status"
verdict '{"a":{"result":""}}'
same 'an empty result is red' 1 "$status"
verdict '{"a":{"result":true}}'
same 'a result that is the boolean true is red' 1 "$status"
said '  and the verdict says the job has no result' 'the job `a` ended in `no result`'
verdict '{"a":{"outputs":{}}}'
same 'a job with no result member is red' 1 "$status"
verdict '{"a":"success"}'
same 'a job whose member is a string and not an object is red' 1 "$status"
verdict '{"a":{"result":"success"},"b":null}'
same 'a job whose member is null is red' 1 "$status"

printf '# the one green shape\n'
verdict '{"a":{"result":"success","outputs":{}},"b":{"result":"success","outputs":{"x":"failure"}}}'
same 'every job in success is green' 0 "$status"
said '  and the verdict counts the jobs' 'green, each of 2 jobs ended in `success`'
verdict '{"a":{"result":"success"}}'
same 'one job in success is green' 0 "$status"

printf '# a verdict that cannot read its jobs is red\n'
verdict ''
same 'an empty NEEDS is red' 1 "$status"
said '  and the verdict says that it read no result' 'NEEDS is not a JSON object'
verdict '{}'
same 'an object with no job is red' 1 "$status"
said '  and the verdict says that it read no result, before it reads an argument' 'NEEDS is not a JSON object'
verdict '[]'
same 'an empty array is red' 1 "$status"
verdict '[{"result":"success"}]'
same 'an array of results is red' 1 "$status"
said '  and the verdict says that it read no result, and does not stop on an error of its own' 'NEEDS is not a JSON object'
verdict '{"a":{"result":"success"}'
same 'JSON that does not close is red' 1 "$status"
verdict 'success'
same 'a bare word is red' 1 "$status"
verdict '"success"'
same 'a JSON string is red' 1 "$status"
verdict 'null'
same 'a JSON null is red' 1 "$status"
log=$(unset NEEDS; sh "$tool" a 2>&1)
status=$?
same 'an unset NEEDS is red' 1 "$status"
log=$(PATH=/nonexistent NEEDS='{"a":{"result":"success"}}' /bin/sh "$tool" a 2>&1)
status=$?
same 'a runner with no python3 is red, on input that is green with one' 127 "$status"

printf '# a job that is named and was not waited for is red\n'
verdict '{"a":{"result":"success"},"b":{"result":"success"}}' a b site
same 'a named job with no member in NEEDS is red, while every member is in success' 1 "$status"
said '  and the verdict names the job' 'the job `site` holds a step of the check and has no member in NEEDS'
said '  and it says so in its last line' 'red, because 1 named jobs were not waited for: site'
verdict '{"a":{"result":"success"},"b":{"result":"success"}}' a b
same 'the same NEEDS with each member named is green' 0 "$status"
verdict '{"a":{"result":"success"},"b":{"result":"failure"}}' a b site
same 'a red job and a job not waited for are red' 1 "$status"
said '  and the verdict names both reasons' 'red, because 1 of 2 jobs did not end in `success`: b and 1 named jobs were not waited for: site'
verdict '{"a":{"result":"success"},"b":{"result":"failure"}}' a
same 'a red job that no argument names is still red' 1 "$status"
log=$(NEEDS='{"a":{"result":"success"}}' sh "$tool" 2>&1)
status=$?
same 'a run that names no job is red, on a NEEDS that is green with one' 1 "$status"
said '  and the verdict says that no job is named' 'no job is named as an argument'
verdict '{"a":{"result":"success"}}' a a
same 'a job named twice is one job' 0 "$status"

# `waited <key=name>... -- <answer>...` runs the wait with those arguments.
# Each <answer> is what one read of the jobs API gives, in order, and the last
# one repeats: `FAIL` is a read that exits 1, `EXIT1,` opens an answer that
# prints its jobs and exits 1, and every other answer is a list
# of `<job name>:<status>:<conclusion>` joined by `,`, or `none` for a run
# that lists no job yet. `limit` and `failures` are the two bounds of the
# wait. It sets `log`, `status`, and `reads` to the count of reads that the
# wait made.
limit=60
failures=5
waited() {
  rm -rf "$scratch/answers"
  mkdir "$scratch/answers"
  names=
  while [ "$#" -gt 0 ] && [ "$1" != -- ]; do
    names="$names
$1"
    shift
  done
  [ "$#" -gt 0 ] && shift
  n=0
  for answer in "$@"; do
    n=$((n + 1))
    printf '%s\n' "$answer" > "$scratch/answers/$n"
  done
  printf '0\n' > "$scratch/answers/count"
  log=$(
    IFS='
'
    set -f
    # shellcheck disable=SC2086
    VERDICT_JOBS_CMD="sh '$scratch/fetch.sh' '$scratch/answers'" \
      VERDICT_POLL_SECONDS=0 VERDICT_WAIT_SECONDS="$limit" VERDICT_FETCH_FAILURES="$failures" \
      sh "$wait_tool" $names 2>&1
  )
  status=$?
  reads=$(cat "$scratch/answers/count")
}

cat > "$scratch/fetch.sh" <<'FETCH'
dir=$1
count=$(($(cat "$dir/count") + 1))
printf '%s\n' "$count" > "$dir/count"
at=$count
while [ ! -f "$dir/$at" ] && [ "$at" -gt 1 ]; do at=$((at - 1)); done
answer=$(cat "$dir/$at")
[ "$answer" = FAIL ] && exit 1
[ "$answer" = GARBAGE ] && { printf 'not json\n'; exit 0; }
code=0
case $answer in EXIT1,*) code=1 answer=${answer#EXIT1,} ;; esac
python3 -c '
import json, sys
jobs = []
if sys.argv[1] != "none":
    for part in sys.argv[1].split(","):
        name, status, conclusion = part.split(":")
        jobs.append({"name": name, "status": status, "conclusion": conclusion or None})
print(json.dumps({"total_count": len(jobs), "jobs": jobs}))
' "$answer"
exit "$code"
FETCH

all_green='Engine binary:completed:success,Site:completed:success,Corpus and tools:completed:success,Engine tests:completed:failure'

printf '# the wait: the decisive case\n'
w3() {
  # `w3 <answer>...` is `waited` with the three jobs of the check.
  waited 'build=Engine binary' 'site=Site' 'headwater=Corpus and tools' -- "$@"
}
w3 'Engine binary:completed:success,Site:in_progress:,Corpus and tools:in_progress:' \
   'Engine binary:completed:success,Site:completed:success,Corpus and tools:in_progress:' \
   "$all_green"
same 'two jobs that have not completed are waited for, and the verdict is then green' 0 "$status"
same '  and the wait read three times' 3 "$reads"
said '  and the verdict saw each of the three' 'green, each of 3 jobs ended in `success`'
limit=0
w3 'Engine binary:completed:success,Site:completed:success,Corpus and tools:in_progress:'
limit=60
same 'a job that never completes is red when the limit passes, while the two others are green' 1 "$status"
said '  and the wait names the job' 'these jobs did not complete: headwater'
said '  and the verdict says that it was not waited for' 'red, because 1 named jobs were not waited for: headwater'

printf '# the wait: a run that lists no job yet, or not each job\n'
w3 none 'Engine binary:in_progress:' "$all_green"
same 'a run that lists no job at the first read is waited for' 0 "$status"
same '  and the wait read three times' 3 "$reads"
limit=0
w3 'Engine binary:completed:success,Corpus and tools:completed:success'
limit=60
same 'a job that the run never lists is red when the limit passes' 1 "$status"
said '  and the wait names the job' 'these jobs did not complete: site'
limit=0
w3 none
limit=60
same 'a run that never lists a job is red' 1 "$status"
limit=0
w3 'Engine binary:queued:success,Site:completed:success,Corpus and tools:completed:success'
limit=60
same 'a job with a conclusion and a status that is not completed is not read as complete' 1 "$status"
limit=0
w3 'Engine binary:completed:success,Site preview:completed:success,Corpus and tools:completed:success'
limit=60
same 'a green job whose name opens with the name of a named job does not stand for it' 1 "$status"
said '  and the wait names the job that the run does not list' 'these jobs did not complete: site'
limit=0
w3 'Engine binary:completed:success,site:completed:success,Corpus and tools:completed:success'
limit=60
same 'a green job whose name differs from the name of a named job by case does not stand for it' 1 "$status"

printf '# the wait: each conclusion that is not success\n'
for conclusion in failure cancelled skipped timed_out neutral action_required stale; do
  w3 "Engine binary:completed:success,Site:completed:$conclusion,Corpus and tools:in_progress:" "$all_green"
  same "a job that ended in $conclusion is red" 1 "$status"
  same "  and the wait stops at the first read, with a job still running" 1 "$reads"
  said "  and the verdict names the conclusion $conclusion" "the job \`site\` ended in \`$conclusion\`"
done
w3 'Engine binary:completed:success,Site:completed:,Corpus and tools:completed:success'
same 'a completed job with no conclusion is red' 1 "$status"
w3 'Engine binary:completed:success,Site:completed:success,Site:completed:failure,Corpus and tools:completed:success'
same 'two jobs with one name, one of them red, are red' 1 "$status"
w3 'Engine binary:completed:success,Site:completed:success,Site:in_progress:,Corpus and tools:completed:success' "$all_green"
same 'two jobs with one name, one of them still running, are waited for' 2 "$reads"
w3 "$all_green"
same 'a red job that no argument names does not make the check red' 0 "$status"
same '  and three green jobs need one read' 1 "$reads"

printf '# the wait: a read that fails\n'
w3 FAIL FAIL "$all_green"
same 'two reads that fail and then a green one are green' 0 "$status"
same '  and the wait read three times' 3 "$reads"
w3 FAIL
same 'a read that always fails is red' 1 "$status"
same '  and the wait stops at the fifth failure in a row' 5 "$reads"
said '  and the wait says so' '5 reads of the jobs of this run failed in a row'
failures=2
w3 FAIL
failures=5
same '  and VERDICT_FETCH_FAILURES sets that count' 2 "$reads"
w3 "EXIT1,$all_green"
same 'a read that prints three green jobs and exits 1 is a failed read, and is red' 1 "$status"
w3 GARBAGE
same 'a read that prints no JSON is a failed read, and is red' 1 "$status"
same '  and the wait stops at the fifth such read, and does not wait for the limit' 5 "$reads"
w3 FAIL FAIL FAIL FAIL 'Engine binary:in_progress:' FAIL FAIL FAIL FAIL "$all_green"
same 'a good read between failed reads starts the count again' 0 "$status"

printf '# the wait: its arguments\n'
waited -- "$all_green"
same 'a wait that names no job is red, on a run that is green' 1 "$status"
said '  and it says that no job is named' 'no job is named as an argument'
same '  and it reads nothing' 0 "$reads"
waited 'build' -- "$all_green"
same 'an argument with no job name is red' 1 "$status"
said '  and the wait names the argument' 'the argument `build` is not `<key>=<job name>`'
waited 'build=' -- "$all_green"
same 'an argument with an empty job name is red' 1 "$status"
said '  and the wait names the argument' 'the argument `build=` is not `<key>=<job name>`'
same '  and it reads nothing' 0 "$reads"
waited 'build=Engine binary' 'site=Site' -- "$all_green"
same 'the wait hands the verdict the key of each named job, and two green jobs are green' 0 "$status"
said '  and the verdict counts two' 'green, each of 2 jobs ended in `success`'
log=$(PATH=/nonexistent /bin/sh "$wait_tool" 'build=Engine binary' 2>&1)
status=$?
same 'a runner with no python3 is red' 127 "$status"

# The workflow sets no `VERDICT_JOBS_CMD`, so the read there is `gh api`. The
# stub below stands for `gh`: it writes its arguments, one to a line, and
# prints three green jobs whatever it is asked. So each case reads what the
# wait asked for, and a wait that asks for the first attempt of a run that was
# run again, or for one job to a page, gets the same green answer and is red
# here on the question alone.
printf '# the wait: the read that the workflow makes\n'
mkdir "$scratch/bin"
cat > "$scratch/bin/gh" <<'GH'
#!/bin/sh
printf '%s\n' "$@" >> "$GH_ASKED"
printf '%s\n' '{"jobs":[{"name":"Engine binary","status":"completed","conclusion":"success"},{"name":"Site","status":"completed","conclusion":"success"},{"name":"Corpus and tools","status":"completed","conclusion":"success"}]}'
GH
chmod +x "$scratch/bin/gh"
# `asked <attempt>` runs the wait with the stub first on `PATH` and with no
# `VERDICT_JOBS_CMD`, in run 77 of `owner/repo`. An empty <attempt> leaves
# `GITHUB_RUN_ATTEMPT` unset. It sets `log`, `status`, and `asked` to the
# arguments of each call of the stub.
asked() {
  rm -f "$scratch/asked"
  log=$(
    unset VERDICT_JOBS_CMD GITHUB_RUN_ATTEMPT
    [ -z "$1" ] || { GITHUB_RUN_ATTEMPT=$1; export GITHUB_RUN_ATTEMPT; }
    PATH="$scratch/bin:$PATH" GH_ASKED="$scratch/asked" GITHUB_REPOSITORY=owner/repo GITHUB_RUN_ID=77 \
      VERDICT_POLL_SECONDS=0 VERDICT_WAIT_SECONDS=0 VERDICT_FETCH_FAILURES=1 \
      sh "$wait_tool" 'build=Engine binary' 'site=Site' 'headwater=Corpus and tools' 2>&1
  )
  status=$?
  asked=$(cat "$scratch/asked" 2>/dev/null)
}
asked 2
same 'with no VERDICT_JOBS_CMD the wait asks gh, and three green jobs are green' 0 "$status"
same '  and it asks once, for the jobs of attempt 2 of the run, 100 to a page' 'api
repos/owner/repo/actions/runs/77/attempts/2/jobs?per_page=100' "$asked"
asked 3
same '  and attempt 3 is asked for as attempt 3' 'api
repos/owner/repo/actions/runs/77/attempts/3/jobs?per_page=100' "$asked"
asked ''
same '  and a run with no GITHUB_RUN_ATTEMPT is asked for as attempt 1' 'api
repos/owner/repo/actions/runs/77/attempts/1/jobs?per_page=100' "$asked"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
