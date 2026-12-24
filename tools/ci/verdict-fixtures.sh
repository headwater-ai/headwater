#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/verdict.sh`, the one step of the job that carries the
# required check name `headwater check (advisory)` (#2680).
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
# It needs `python3`, which the verdict itself needs, and writes no file.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/ci/verdict.sh"

[ -f "$tool" ] || {
  printf 'no verdict at %s, so no case below can run.\n' "$tool" >&2
  exit 1
}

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

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
