#!/bin/sh
# What a build owes before it opens its pull request, in one call and in the
# order `.claude/agents/hw-build.md` states: merge `origin/main`, check the format, review
# the hand-built site pages, rebuild the engine, regenerate, the commit gate, and the
# fixture suites CI runs over the tree. The workspace test suite is left to CI,
# and `--full` re-blesses and runs it here too, between the regenerate and the gate.
#
#     sh tools/run/pre-pr.sh <issue|none>     in the builder's own worktree, on its branch
#     sh tools/run/pre-pr.sh <issue|none> --full     the same, with the workspace suite
#     sh tools/run/pre-pr.sh <issue|none> --only <name>[,<name>...]     rerun only the named steps and fixture suites
#     sh tools/run/pre-pr.sh <issue|none> --failed     rerun only what the previous run recorded as failed
#
# The sequence was eight commands in the definition, and each builder typed
# them in its own order and skipped the one it forgot: seven of ten vetoes in
# one run were a Format, Lint or unblessed-fixture failure. The order never
# varies, so it is a script, and a step it does not run is named in the
# block. Clippy is not here: `tools/engine/clippy.sh` runs CI's pinned
# toolchain once per build, and the definition says when.
#
# The `suite` step is not in the default run (owner, 2026-12-22). CI runs
# the suite in `Engine tests`, on a hosted runner, so a run here repeats it,
# and it was 1,278 s of the 1,665 s run measured below. A default run that
# passes prints `PRE-PR: ok, workspace suite not run`, and its `SUITE:` line
# leaves the suite to CI, so a skip never reads as a pass. The suite step also re-blesses the
# recorded engine fixtures, so after a default run a stale one shows only in
# CI. `.claude/agents/hw-build.md` says how a builder blesses the crates it
# changed, and when it runs `--full`.
#
# Four suites under `tools/probe/` are in no default run and in no `--full`
# run, and CI runs none of them (owner, 2026-12-22): `oracle-fixtures.sh`,
# `probe-oracle-fixtures.sh`, `probe-record-fixtures.sh` and
# `campaign-fixtures.sh`. They test the graders, the recorder and the campaign
# tools, which matter when a paid run starts, so `tools/probe/grader-check.sh`
# runs them before the first paid session and refuses to spend when one fails.
# A change to `engine/`, `docs/` or `tools/probe/` can therefore break one
# unseen until the next paid run. `--only <path>` still runs each one here,
# and a default run never clears a failure of one that is on record.
#
# It stops at the first failed step, prints the block with that step named
# and the log it wrote, and exits 1; the builder repairs and runs it again.
# The fixture suites run as a set, and the block names every one that failed.
#
# A partial run reruns only what it names, so a builder that repairs one
# failure does not wait on the steps that passed (#2248). A name is a step
# (`merge`, `fmt`, `site`, `build`, `generate`, `suite`, `check`, `fixtures`), a
# path of the fixture list, or one of the four probe suites above. `--failed` names what the previous run of the same
# issue failed, which each run records in `failed` under its logs directory:
# a run with no selection writes that record new, and a partial run updates
# the names it ran. Neither clears a failure of a step that it skipped: a
# recorded `suite` failure outlives a default run, and a recorded `site`
# failure outlives a run with no browser. A log is not the record, because a
# step a later run did not reach keeps its older log. The selected steps run
# in the order of the `--full` run and stop at the first failure. A partial run
# merges `origin/main` only when `merge` is named, because a merge in the
# middle of a repair can bring in a failure of its own. It rebuilds the engine
# whenever a selected step runs it (`generate`, `check` and every fixture
# suite), because a binary built before the edit gives a false result. A
# partial run never prints `PRE-PR: ok`, whatever its result: it prints
# `PRE-PR: partial ok (<names>)` or `PRE-PR: partial, failed at <step>
# (<names>)`. The `PRE-PR: ok` that a pull request cites comes from one run
# with no selection on its final head. `--full` takes no selection beside it.
#
# The `site` step runs `python3 tools/site/review-site.py site`, one of the
# readings that CI takes of the hand-built pages: a page that scrolls sideways at phone
# width, or a first focusable element that shows no focus. #2360, #2368 and
# #2369 each met that finding in CI, after this script had passed. It runs on
# every branch and not only on one that touches `site/`, because it took 2.6 s
# on this host on 2026-12-14. Its exit 3 is a host with no browser, where it
# read no page: the run goes on, and the first line then ends in `, site
# review skipped`, so a skip never reads as a pass. Every other exit
# that is not 0 fails the step, its exit 2 of an unmet assumption included.
#
# The fixture suites run at once, at most `HW_PRE_PR_JOBS` of them (default
# 4), each to its own log and in no fixed order; the block names the failures
# in the order of the list. A suite that writes the tree runs alone,
# after the batch has ended, and the `serial` variable names each one:
#
#   serial: tools/taxonomy/n8n-fixtures.sh  writes the n8n figures under `docs/taxonomies/` and `docs/evaluations/`, and `tools/repo/diataxis-facet-fixtures.sh` copies `docs/taxonomies` while it runs
#   serial: .claude/hooks/fixtures.sh  plants `docs/obligations/9999-a-fixture-that-this-runner-removes.md` in this checkout and moves the engine and each `.claude/hooks/*.sh` aside and back, so a suite that reads the tree beside it can fail (2026-12-05, #2249)
#
# A pre-pr.sh stopped by INT, TERM or HUP stops each suite it started, and
# the direct children of each, before it exits.
# Most take seconds.
# `tools/engine/engine-readme-fixtures.sh` is here because #1959 (PR #1991)
# printed `PRE-PR: ok` and failed it in CI, on a new crate with no row in
# `engine/README.md`. The eleven suites from `tools/cite/check-citations-fixtures.sh`
# to `tools/taxonomy/n8n-fixtures.sh` read the corpus, run offline and took
# 0-19 s each on 2026-11-22, and #1959 broke the README one in CI after
# `PRE-PR: ok`, so the product owner ruled them in (run 20261122-0114).
# `tools/site/render-tutorial-fixtures.sh` holds the tutorial pins (#2408) and
# `tools/ci/route-fixtures.sh` reads `ci.yml` (#2680): a build that edits
# either passed here and failed in CI, and each took under a second on
# 2026-12-26.
#
# Every suite runs with SIGPIPE ignored, as the Actions runner runs it. A
# script that writes to a reader that stopped early gets a write error there,
# and with the default action it ended quietly here: PR #2739 failed 26 cases
# in CI after `PRE-PR: ok`.
# `tools/taxonomy/n8n-fixtures.sh` runs with `HEADWATER_BLESS=1`, so it
# re-records the n8n fixture figures the way the suite re-records the engine's
# recorded fixtures, and a person no longer retypes them (#2165).
#
# These figures are of runs with the suite step, which is now `--full`, and
# with the four probe suites, which no run takes by default now.
# A full run took 2,207 to 2,744 s (median 2,502 s) over 29 complete runs on
# this host from 2026-11-25 to 2026-11-30, measured from the times of the step
# logs (#2162). The bless and workspace suite step took a median 1,303 s, and
# `engine/crates/cli/tests/merge_provocation.rs` alone was about 450 s of it.
# The four probe suites together took a median 1,024 s. Those runs ran the
# fixture suites one at a time. With the batch of four (#2248), one complete
# full run on this host on 2026-12-05 took 1,665 s: 1,278 s for the suite step
# and 314 s for all 24 fixture suites. On the same tree and engine that day,
# the 24 suites one at a time took 943 s. So the batch saves about 630 s of
# a full run here, and the suite step was most of what was left. A build
# on a busy host can still outlast one Bash call, which ends at 600,000 ms:
# start either run in the background and wait on its last line, as
# `.claude/agents/hw-build.md` says.
#
# Exit 0 when every selected step passed. Exit 2 on a refused argument, on
# `--full` beside a selection, on a name that is
# neither a step nor a suite this script runs, on `--failed` with no failure recorded, on a job bound that is not a positive whole number,
# on the main checkout, and on `main` itself.
#
# The default list is kept by hand, and it is not every suite CI runs: some
# need a built site, a browser, a release binary or minutes, and that would
# make this script the CI job. So each other fixture script that a workflow
# runs is named below by its exact path, with the reason it is not run here.
# `tools/run/pre-pr-fixtures.sh` fails when a suite CI runs is in neither the
# default list nor this one, when a line here has no reason or names a suite
# CI no longer runs, and when a line uses a glob (#1995). A new suite in CI
# goes into one list or the other.
#
#   not run here: .claude/tutorial/fixtures.sh  drives the tutorial end to end against a released engine in a scratch repository; minutes
#   not run here: .githooks/fixtures.sh  tests the commit gate's refusals on planted commits; this script runs that gate itself
#   not run here: tools/ci/beside-fixtures.sh  tests a CI helper on planted suites; reads no corpus content a build edits
#   not run here: tools/ci/governed-scope-fixtures.sh  tests a jq filter of the CI job summary on planted JSON; reads no corpus content a build edits
#   not run here: tools/ci/verdict-fixtures.sh  tests the verdict of the advisory check on planted results; reads no corpus content a build edits
#   not run here: tools/engine/color-fixtures.sh  takes about three minutes on the host (measured 2026-11-22)
#   not run here: tools/hw-cargo-fixtures.sh  tests the cargo slot wrapper against a stub cargo; reads no corpus content a build edits
#   not run here: tools/hw-cargo-link-fixtures.sh  tests the cargo slot wrapper's ownership of a pooled target; reads no corpus content a build edits
#   not run here: tools/probe/campaign-drive-fixtures.sh  tests the campaign driver on planted batches; reads no corpus content a build edits
#   not run here: tools/probe/grader-check-fixtures.sh  tests the check before a paid run on stub suites; reads no corpus content a build edits
#   not run here: tools/probe/try-fixtures.sh  tests the tuning round's verbs on planted trees; reads no corpus content a build edits
#   not run here: tools/repo/fix-fixed-point-fixtures.sh  tests the fixed-point step against a stub engine; this script runs the commit gate itself
#   not run here: tools/repo/id-store-fixtures.sh  tests the identifier claim store's merges in scratch repositories; reads no corpus content a build edits
#   not run here: tools/repo/new-worktree-fixtures.sh  tests the worktree script on scratch repositories; reads no corpus content a build edits
#   not run here: tools/repo/retire-worktree-fixtures.sh  tests the retirement sweep on scratch repositories; reads no corpus content a build edits
#   not run here: tools/run/board-move-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/build-note-fixtures.sh  fakes gh and tests a run tool on planted scratch directories; reads no corpus content a build edits
#   not run here: tools/run/cases-only-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/iterate-fixtures.sh  fakes claude and gh, and tests the loop script on scratch repositories; reads no corpus content a build edits
#   not run here: tools/run/mutants-fixtures.sh  fakes cargo and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/gate-fixtures.sh  tests the script that runs this one, on stub steps and a scratch repository; reads no corpus content a build edits
#   not run here: tools/run/ci-done-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/ci-wait-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/disk-free-fixtures.sh  fakes df and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/gh-issue-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/integrate-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/pre-pr-fixtures.sh  tests this script itself; a build that edits it runs it
#   not run here: tools/run/pr-settled-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/relevance-grade-fixtures.sh  tests a run tool on planted histories and logs; reads no corpus content a build edits
#   not run here: tools/run/rerank-experiment-fixtures.sh  tests a run tool on planted grades; reads no corpus content a build edits
#   not run here: tools/run/run-census-fixtures.sh  tests a run tool on planted transcripts; reads no corpus content a build edits
#   not run here: tools/run/run-dir-fixtures.sh  tests a run tool on scratch run directories; reads no corpus content a build edits
#   not run here: tools/run/shadow-capture-fixtures.sh  tests a run tool on planted shadow logs; reads no corpus content a build edits
#   not run here: tools/run/shadow-mine-fixtures.sh  tests a run tool on planted shadow logs; reads no corpus content a build edits
#   not run here: tools/run/supervise-fixtures.sh  tests the restart loop against a stub parent; reads no corpus content a build edits
#   not run here: tools/run/verify-setup-fixtures.sh  tests a run tool on scratch repositories; reads no corpus content a build edits
#   not run here: tools/run/wait-for-fixtures.sh  tests a run tool on planted conditions; reads no corpus content a build edits
#   not run here: tools/site/fetch-apt-fixtures.sh  serves a release from a local HTTP server; a step of the `headwater` job of ci.yml
#   not run here: tools/site/figures-fixtures.sh  runs the site's publish steps on a scratch tree; a step of the `headwater` job of ci.yml, which runs after the merge alone
#   not run here: tools/site/release-index-fixtures.sh  serves a list of releases from a local HTTP server; a step of the `headwater` job of ci.yml
#   not run here: tools/site/site-analytics-fixtures.sh  tests a site checker that needs a browser; a step of the site jobs
#   not run here: tools/site/site-asset-size-fixtures.sh  tests a site checker on planted files; a step of the site jobs
#   not run here: tools/site/site-canonical-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-console-fixtures.sh  tests a site checker that needs a browser; a step of the site jobs
#   not run here: tools/site/site-figures-fixtures.sh  tests the hand-built site pages; a step of the site jobs
#   not run here: tools/site/site-footer-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-fragments-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-indexnow-fixtures.sh  tests the sitemap dates and a dry run of the IndexNow submission; a step of the site jobs
#   not run here: tools/site/site-links-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-live-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-noindex-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-redirects-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-review-fixtures.sh  tests a site review tool that needs a browser; a step of the site jobs
#
#     PRE-PR: ok, workspace suite not run | failed at <step>      a default run; `--full` prints `ok` alone; a partial run prints `partial ok (<names>)` or `partial, failed at <step> (<names>)`; `, site review skipped` follows when this host has no browser
#     MERGED: origin/main at <sha>, <n> commits brought in | conflict on <files>
#     BUILT: <engine>
#     GENERATED: ok
#     SUITE: pass | fail | not run, left to CI
#     FMT: ok | fail
#     SITE: ok | fail | skipped, no browser
#     CHECK: ok | fail
#     FIXTURES: ok | failed: <names>
#     MOVED: <file>          one per line: what the regenerate, the n8n bless and, when it ran, the suite's bless changed, for the builder to read and commit
#     LOGS: <dir>            one log per step and per suite, the record `--failed` reads, and `jobs/` with the exit status of each suite; the last line of every run that exits 0 or 1
#     a step that a run did not get to reads `not reached`, and one that a partial run did not select reads `not selected`
#
# The logs go under `$CLAUDE_JOB_DIR/tmp/issue-<N>/pre-pr/<branch>/`, with `~`
# for each `/` of the branch, so the tree is left with nothing but the files
# the regenerate moved. `none` puts `run-lessons` for the issue. The branch is
# in the path because two slices of one issue in one job ran at once and each
# deleted the status files of the other (#2405, #2452). A pid would keep them
# apart too, and `--failed` could then not find the record of the run before.
# `HEADWATER_SCRATCH` overrides that root, and a shell outside the harness gets a temporary
# directory. Every cargo command goes through `tools/hw-cargo`, as the run
# policy requires, and the engine is resolved as every other consumer
# resolves it, by `tools/repo/resolve-engine.sh`. `HW_FETCH_TIMEOUT` is the
# bound of the fetch in seconds, 120 by default. For a fixture:
# `HEADWATER_ENGINE` names the engine, `HW_CARGO` the wrapper,
# `HW_SITE_REVIEW` the site review and `HW_PRE_PR_FIXTURES` the fixture list.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
cargo=${HW_CARGO:-$root/tools/hw-cargo}
review=${HW_SITE_REVIEW:-$root/tools/site/review-site.py}
fixtures=${HW_PRE_PR_FIXTURES:-".claude/agents/fixtures.sh .claude/skills/fixtures.sh .claude/hooks/fixtures.sh tools/repo/developing-fixtures.sh tools/repo/engine-resolver-fixtures.sh tools/repo/collation-fixtures.sh tools/repo/scratch-cleanup-fixtures.sh tools/engine/build-declaration-fixtures.sh tools/engine/engine-readme-fixtures.sh tools/cite/check-citations-fixtures.sh tools/repo/decision-record-fixtures.sh tools/repo/decision-register-fixtures.sh tools/repo/diataxis-facet-fixtures.sh tools/repo/diataxis-fixtures.sh tools/repo/integrations-fixtures.sh tools/repo/library-index-fixtures.sh tools/repo/obligation-register-fixtures.sh tools/repo/readme-fixtures.sh tools/repo/release-guide-fixtures.sh tools/taxonomy/n8n-fixtures.sh tools/ci/probe-gate-fixtures.sh tools/ci/release-gate-fixtures.sh tools/ci/merge-gate-fixtures.sh tools/ci/route-fixtures.sh tools/site/render-tutorial-fixtures.sh"}
# The suites that only `--only`, or a `--failed` after one, runs. The header says why.
by_name='tools/probe/probe-record-fixtures.sh tools/probe/campaign-fixtures.sh tools/probe/oracle-fixtures.sh tools/probe/probe-oracle-fixtures.sh'
# The suites of the list that run alone, after the concurrent batch. The
# header gives the reason for each.
serial='.claude/hooks/fixtures.sh tools/taxonomy/n8n-fixtures.sh'
jobs=${HW_PRE_PR_JOBS:-4}
fetch_bound=${HW_FETCH_TIMEOUT:-120}
steps='merge fmt site build generate suite check fixtures'

usage() {
    sed -n '/^#     sh tools\/run\/pre-pr.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

[ $# -ge 1 ] || usage
case $1 in
    none) tag=run-lessons ;;
    '' | -* | *[!0-9]*) echo "pre-pr: \`$1\` is not an issue number or \`none\`." >&2; exit 2 ;;
    *) tag="issue-$1" ;;
esac
shift
only='' rerun_failed='' full=''
while [ $# -gt 0 ]; do
    case $1 in
        --only)
            [ $# -ge 2 ] && [ -n "$2" ] || usage
            only="$only $(printf '%s' "$2" | tr ',' ' ')"
            shift 2
            ;;
        --failed) rerun_failed=yes; shift ;;
        --full) full=yes; shift ;;
        *) echo "pre-pr: \`$1\` is none of \`--full\`, \`--only <name>[,<name>...]\` and \`--failed\`." >&2; exit 2 ;;
    esac
done
if [ -n "$full" ] && [ -n "$only$rerun_failed" ]; then
    echo "pre-pr: \`--full\` runs every step, so it takes no \`--only\` or \`--failed\` beside it." >&2; exit 2
fi
case $jobs in
    '' | *[!0-9]* | 0) echo "pre-pr: HW_PRE_PR_JOBS is \`$jobs\`, and the job bound is a positive whole number." >&2; exit 2 ;;
esac

tree=$(pwd -P)
gitdir=$(git rev-parse --absolute-git-dir 2>/dev/null) || { echo "pre-pr: not inside a git worktree." >&2; exit 2; }
common=$(cd "$(git rev-parse --git-common-dir)" 2>/dev/null && pwd -P)
gitdir=$(cd "$gitdir" && pwd -P)
if [ "$gitdir" = "$common" ]; then
    echo "pre-pr: this is the main checkout, and a build never runs here. Run it in the worktree the harness made for you." >&2
    exit 2
fi
branch=$(git symbolic-ref --short -q HEAD)
if [ -z "$branch" ] || [ "$branch" = main ]; then
    echo "pre-pr: the tree is on \`${branch:-a detached HEAD}\`, and a build runs on its own branch." >&2
    exit 2
fi

# git refuses `~` in a branch name, so no two branches share one directory.
own="$tag/pre-pr/$(printf '%s' "$branch" | tr / '~')"
if [ -n "${HEADWATER_SCRATCH:-}" ]; then
    logs="$HEADWATER_SCRATCH/$own"
elif [ -n "${CLAUDE_JOB_DIR:-}" ]; then
    logs="$CLAUDE_JOB_DIR/tmp/$own"
else
    logs=$(mktemp -d) || exit 1
fi
mkdir -p "$logs" || exit 1
# What the last run failed, one step or suite per line, for `--failed`. The
# header says which run writes what; a log is no record, because a step a later run did not reach keeps its old log.
record="$logs/failed"

# --- the selection -----------------------------------------------------------
sel=''
for name in $only; do
    case " $steps $fixtures $by_name " in
        *" $name "*) ;;
        *) echo "pre-pr: \`$name\` is neither a step ($steps) nor a suite of the fixture list." >&2; exit 2 ;;
    esac
    case " $sel " in *" $name "*) ;; *) sel="$sel $name" ;; esac
done
if [ -n "$rerun_failed" ]; then
    recorded=$(cat "$record" 2>/dev/null)
    [ -n "$recorded" ] || { echo "pre-pr: no failure is recorded in $record, so nothing is left to rerun; run the gate with no selection." >&2; exit 2; }
    for name in $recorded; do
        case " $sel " in *" $name "*) ;; *) sel="$sel $name" ;; esac
    done
fi
sel=${sel# }
# want NAME: the step or suite is in this run. A run with no selection takes
# everything, except that only `--full` takes the workspace suite.
want() {
    if [ -z "$sel" ]; then
        [ "$1" != suite ] || [ -n "$full" ]
        return
    fi
    case " $sel " in *" $1 "*) return 0 ;; esac
    return 1
}
want_suite() {
    # A suite of `by_name` runs only when it is itself selected.
    case " $by_name " in *" $1 "*) [ -n "$sel" ] && want "$1"; return ;; esac
    want fixtures || want "$1"
}
want_fixtures() {
    for f in $fixtures $by_name; do want_suite "$f" && return 0; done
    return 1
}
# The engine is rebuilt whenever a selected step runs it: `generate`, the
# commit gate and the fixture suites all read `engine/target`, and a binary
# built before the last edit or merge gives a false result.
want_build() { want build || want generate || want check || want_fixtures; }

skipped='not reached'
[ -n "$sel" ] && skipped='not selected'
merged=$skipped built=$skipped generated=$skipped suite=$skipped fmt=$skipped site=$skipped check=$skipped fixt=$skipped
want merge && merged='not reached'
want fmt && fmt='not reached'
want site && site='not reached'
want_build && built='not reached'
want generate && generated='not reached'
if want suite; then
    suite='not reached'
elif [ -z "$sel" ]; then
    suite='not run, left to CI (`--full` runs it here)'
    grep -qx suite "$record" 2>/dev/null && suite="$suite; an earlier run recorded it as failed, and \`--failed\` reruns it"
fi
want check && check='not reached'
want_fixtures && fixt='not reached'

passed_names='' failed_names=''
# write_record: a partial run drops what it passed or failed from the old
# record and adds what it failed. A run with no selection writes what it
# failed, and keeps from the old record only a step it skipped.
write_record() {
    keep=''
    for name in $(cat "$record" 2>/dev/null); do
        case " $passed_names $failed_names " in *" $name "*) continue ;; esac
        if [ -z "$sel" ]; then
            case "$name:$suite:$site" in
                suite:'not run'*) ;;
                site:*:skipped*) ;;
                *) case " $by_name " in *" $name "*) ;; *) continue ;; esac ;;
            esac
        fi
        keep="$keep $name"
    done
    new="$keep $failed_names"
    if [ -n "$(printf '%s' "$new" | tr -d ' ')" ]; then
        printf '%s\n' $new > "$record"
    else
        rm -f "$record"
    fi
}

# finish <ok|failed at step>: the block, then the exit. Only a run with no
# selection prints `PRE-PR: ok`, because a pull request cites that line as the gate.
finish() {
    write_record
    ok=ok
    case $suite in 'not run'*) ok="$ok, workspace suite not run" ;; esac
    case $site in skipped*) ok="$ok, site review skipped" ;; esac
    if [ -z "$sel" ]; then
        [ "$1" = ok ] && printf 'PRE-PR: %s\n' "$ok" || printf 'PRE-PR: %s\n' "$1"
    elif [ "$1" = ok ]; then
        printf 'PRE-PR: partial %s (%s)\n' "$ok" "$sel"
    else
        printf 'PRE-PR: partial, %s (%s)\n' "$1" "$sel"
    fi
    printf 'MERGED: %s\nBUILT: %s\nGENERATED: %s\nSUITE: %s\nFMT: %s\nSITE: %s\nCHECK: %s\nFIXTURES: %s\n' \
        "$merged" "$built" "$generated" "$suite" "$fmt" "$site" "$check" "$fixt"
    git status --porcelain 2>/dev/null | sed 's/^...//' | while IFS= read -r file; do
        printf 'MOVED: %s\n' "$file"
    done
    printf 'LOGS: %s\n' "$logs"
    case $1 in ok) exit 0 ;; *) exit 1 ;; esac
}
# step_failed <step>: record the step and print the block.
step_failed() {
    failed_names="$failed_names $1"
    finish "failed at $1"
}

# --- merge -------------------------------------------------------------------
if want merge; then
    # Bounded, because SSH to github.com can hang with no error (#2443). A
    # host with no `timeout` fetches with no bound.
    set -- git fetch -q origin
    command -v timeout > /dev/null 2>&1 && set -- timeout "$fetch_bound" "$@"
    "$@" > "$logs/fetch.log" 2>&1
    case $? in
        0) merged='' ;;
        124) merged="fetch stopped after $fetch_bound s with no answer ($logs/fetch.log)" ;;
        *) merged="fetch failed ($logs/fetch.log)" ;;
    esac
    [ -z "$merged" ] || { failed_names="$failed_names merge"; finish 'failed at fetch'; }
    before=$(git rev-parse HEAD)
    if ! git merge --no-edit origin/main > "$logs/merge.log" 2>&1; then
        conflicts=$(git diff --name-only --diff-filter=U 2>/dev/null | tr '\n' ' ')
        git merge --abort > /dev/null 2>&1
        merged="conflict on ${conflicts:-see $logs/merge.log}"
        step_failed merge
    fi
    brought=$(git rev-list --count "$before..origin/main" 2>/dev/null || echo '?')
    merged="origin/main at $(git rev-parse --short origin/main), $brought commits brought in"
    # A release branch merges only origin/main, never the head of an open pull
    # request (#2431): the v0.12.0 branch merged #2421's head, and the release
    # met it again as an add/add conflict (#2427). "A commit of an open pull
    # request that main does not hold" is read here as "a merged parent that
    # origin/main does not hold", which needs no network and is the stricter
    # rule the release guide states. A branch with another name is not read.
    case $branch in
        release-*)
            foreign=
            for commit in $(git rev-list --merges origin/main..HEAD 2>/dev/null); do
                for parent in $(git rev-list --parents -n 1 "$commit" | cut -d' ' -f3-); do
                    if ! git merge-base --is-ancestor "$parent" origin/main 2>/dev/null; then
                        foreign=$commit
                        break 2
                    fi
                done
            done
            if [ -n "$foreign" ]; then
                merged="release branch merged $(git rev-parse --short "$foreign"), whose parent origin/main does not hold; a release branch merges only origin/main (docs/process/how-to/cut-a-release.md)"
                step_failed merge
            fi
            ;;
    esac
    passed_names="$passed_names merge"
fi

# --- format ------------------------------------------------------------------
# First after the merge, because it takes seconds and reads only the source:
# when the suite ran by default, #2088's first pass waited 21 minutes on the suite to fail here in 2 seconds.
if want fmt; then
    if ! sh "$cargo" fmt --manifest-path engine/Cargo.toml --all -- --check > "$logs/fmt.log" 2>&1; then
        fmt="fail ($logs/fmt.log)"
        step_failed fmt
    fi
    fmt=ok
    passed_names="$passed_names fmt"
fi

# --- the site review ---------------------------------------------------------
# Before the build, because it takes seconds and needs no engine. A skip is in
# neither list of names, so it clears no failure that an earlier run recorded.
if want site; then
    python3 "$review" site > "$logs/site.log" 2>&1
    case $? in
        0) site=ok; passed_names="$passed_names site" ;;
        3) site="skipped, no browser on this host, so no page was read ($logs/site.log)" ;;
        *) site="fail ($logs/site.log)"; step_failed site ;;
    esac
fi

# --- build -------------------------------------------------------------------
if want_build; then
    if ! sh "$cargo" build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked > "$logs/build.log" 2>&1; then
        built="fail ($logs/build.log)"
        step_failed build
    fi
    if [ -n "${HEADWATER_ENGINE:-}" ]; then
        engine=$HEADWATER_ENGINE
    else
        . "$root/tools/repo/resolve-engine.sh"
        if ! engine=$(hw_resolve_engine_bin "$tree"); then
            built="built, and no engine resolves under $tree/engine/target"
            step_failed build
        fi
    fi
    built=$engine
    passed_names="$passed_names build"
fi

# --- generate ----------------------------------------------------------------
if want generate; then
    if ! "$engine" generate --root "$tree" > "$logs/generate.log" 2>&1; then
        generated="fail ($logs/generate.log)"
        step_failed generate
    fi
    generated=ok
    passed_names="$passed_names generate"
fi

# --- the suite, blessing the recorded fixtures it moves: `--full` or by name --
if want suite; then
    if ! HEADWATER_BLESS=1 sh "$cargo" test --workspace --no-fail-fast --manifest-path engine/Cargo.toml > "$logs/suite.log" 2>&1; then
        suite="fail ($logs/suite.log)"
        step_failed suite
    fi
    suite=pass
    passed_names="$passed_names suite"
fi

# --- the commit gate: what pre-push and pre-commit refuse ---------------------
if want check; then
    if ! "$engine" generate --check --root "$tree" > "$logs/generate-check.log" 2>&1; then
        check="fail, generate --check ($logs/generate-check.log)"
        step_failed check
    fi
    if ! "$engine" check --strict --root "$tree" > "$logs/check.log" 2>&1; then
        check="fail, check --strict ($logs/check.log)"
        step_failed check
    fi
    # What CI runs in "The change this branch carries" (#2497). A blocking
    # control on the change alone, such as CT-REL-12 on an added file, is no
    # finding of the run over the whole tree.
    if ! manifest=$("$engine" change "$(git merge-base origin/main HEAD)" "$logs/change" --root "$tree" 2> "$logs/change.log"); then
        check="fail, headwater change ($logs/change.log)"
        step_failed check
    fi
    if ! "$engine" check --strict --change "$manifest" --root "$tree" > "$logs/check-change.log" 2>&1; then
        check="fail, check --strict --change ($logs/check-change.log)"
        step_failed check
    fi
    check=ok
    passed_names="$passed_names check"
fi

# --- the fixture suites CI runs over the tree ---------------------------------
# The batch runs at most $jobs suites at once, each to its own log, and each
# job leaves its exit status in a file under $logs/jobs. The serial suites
# run one at a time after the batch has ended, so a suite that writes the
# tree never runs beside one that reads it.
if want_fixtures; then
    state="$logs/jobs"
    # The status files of the run before go, by their name and with no recursive
    # delete. A link would take the delete out of the logs of this branch.
    if [ -L "$state" ]; then
        echo "pre-pr: $state is a link, so the status files of the run before are not deleted through it." >&2
        exit 2
    fi
    mkdir -p "$state" || exit 1
    rm -f -- "$state"/job-*
    batch='' alone=''
    for f in $fixtures $by_name; do
        [ -f "$tree/$f" ] && want_suite "$f" || continue
        case " $serial " in
            *" $f "*) alone="$alone $f" ;;
            *) batch="$batch $f" ;;
        esac
    done
    # run_suite <path>: one suite, blessed if it is the n8n suite. It is always
    # started with `&`, so its exec replaces only the job, and the pid that
    # `$!` names is the suite itself. An ignored signal stays ignored over
    # the exec, and the header says why SIGPIPE is.
    run_suite() {
        trap '' PIPE
        case $1 in
            # Blessed like the engine's recorded fixtures: it writes the n8n figures
            # from the run, and the files it wrote show on `MOVED:` (#2165).
            tools/taxonomy/n8n-fixtures.sh) HEADWATER_BLESS=1 exec sh "$tree/$1" ;;
            *) exec sh "$tree/$1" ;;
        esac
    }
    # A killed pre-pr.sh stops the suites it started, and the children each
    # one started, before it exits.
    stop_suites() {
        for pidfile in "$state"/*.pid; do
            [ -f "$pidfile" ] || continue
            pid=$(cat "$pidfile")
            [ -n "$pid" ] || continue
            pkill -TERM -P "$pid" 2>/dev/null
            kill -TERM "$pid" 2>/dev/null
        done
    }
    trap 'stop_suites; exit 130' INT TERM HUP
    started=0
    # Every state file opens `job-`, so none is a dot file that `ls` and `*`
    # pass over: the three suites under `.claude/` would otherwise never
    # count as finished.
    finished() { ls "$state" | grep -c '\.status$'; }
    for f in $batch; do
        while [ $((started - $(finished))) -ge "$jobs" ]; do sleep 1; done
        name=$(printf '%s' "$f" | tr '/' '-')
        (
            run_suite "$f" > "$logs/$name.log" 2>&1 &
            echo $! > "$state/job-$name.pid"
            wait $!
            echo $? > "$state/job-$name.part"
            mv "$state/job-$name.part" "$state/job-$name.status"
        ) &
        started=$((started + 1))
    done
    # The batch ends before any serial suite starts.
    wait
    for f in $alone; do
        name=$(printf '%s' "$f" | tr '/' '-')
        run_suite "$f" > "$logs/$name.log" 2>&1 &
        echo $! > "$state/job-$name.pid"
        wait $!
        echo $? > "$state/job-$name.status"
    done
    trap - INT TERM HUP
    # Read the statuses in the order of the list, so the names are stable.
    failed=''
    for f in $batch $alone; do
        name=$(printf '%s' "$f" | tr '/' '-')
        if [ "$(cat "$state/job-$name.status" 2>/dev/null)" = 0 ]; then
            passed_names="$passed_names $f"
        else
            failed="$failed $f"
        fi
    done
    if [ -n "$failed" ]; then
        # In the order of the list, the serial suites in their place.
        ordered=''
        for f in $fixtures $by_name; do
            case " $failed " in *" $f "*) ordered="$ordered $f" ;; esac
        done
        failed_names="$failed_names$ordered"
        fixt="failed:$ordered"
        finish 'failed at fixtures'
    fi
    fixt=ok
fi

finish ok
