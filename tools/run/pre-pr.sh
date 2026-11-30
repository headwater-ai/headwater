#!/bin/sh
# What a build owes before it opens its pull request, in one call and in the
# order `.claude/agents/hw-build.md` states: merge `origin/main`, check the format, rebuild the
# engine, regenerate, re-bless and run the workspace suite,
# the commit gate, and the fixture suites CI runs over the tree.
#
#     sh tools/run/pre-pr.sh <issue|none>     in the builder's own worktree, on its branch
#
# The sequence was eight commands in the definition, and each builder typed
# them in its own order and skipped the one it forgot: seven of ten vetoes in
# one run were a Format, Lint or unblessed-fixture failure, and the one
# workspace-wide run a build owes was the step most often left to the
# verifier. The order never varies, so it is a script, and a step cannot be
# skipped. Clippy is not here: `tools/engine/clippy.sh` runs CI's pinned
# toolchain once per build, and the definition says when.
#
# It stops at the first failed step, prints the block with that step named
# and the log it wrote, and exits 1; the builder repairs and runs it again.
# The fixture suites run as a set, and the block names every one that failed.
# Most take seconds. `tools/probe/probe-record-fixtures.sh` took 79 to 306 s
# (about 80 or about 290 s) and `tools/probe/campaign-fixtures.sh` 382 to
# 467 s (median 440 s) over the runs measured below. Both need `bwrap`, and they
# are here because PR #1894 printed `PRE-PR: ok` and failed in CI 9 cases
# of the one suite they then were. The two oracle suites are here because #1902
# printed `PRE-PR: ok` and went red in CI on two `oracle-fixtures.sh` cases.
# `tools/engine/engine-readme-fixtures.sh` is here because #1959 (PR #1991)
# printed `PRE-PR: ok` and failed it in CI, on a new crate with no row in
# `engine/README.md`. The eleven suites from `tools/cite/check-citations-fixtures.sh`
# to `tools/taxonomy/n8n-fixtures.sh` read the corpus, run offline and took
# 0-19 s each on 2026-11-22, and #1959 broke the README one in CI after
# `PRE-PR: ok`, so the product owner ruled them in (run 20261122-0114).
# `tools/taxonomy/n8n-fixtures.sh` runs with `HEADWATER_BLESS=1`, so it
# re-records the n8n fixture figures the way the suite re-records the engine's
# recorded fixtures, and a person no longer retypes them (#2165).
#
# A full run took 2,207 to 2,744 s (median 2,502 s) over 29 complete runs on
# this host from 2026-11-25 to 2026-11-30, measured from the times of the step
# logs (#2162). The bless and workspace suite step took a median 1,303 s, and
# `engine/crates/cli/tests/merge_provocation.rs` alone was about 450 s of it.
# The four probe suites together took a median 1,024 s. So no caller finishes
# this script inside one Bash call, which ends at 600,000 ms: start it in the
# background and wait on its last line, as `.claude/agents/hw-build.md` says.
#
# Exit 0 when every step passed. Exit 2 on a refused
# argument, on the main checkout, and on `main` itself.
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
#   not run here: tools/engine/color-fixtures.sh  takes about three minutes on the host (measured 2026-11-22)
#   not run here: tools/hw-cargo-fixtures.sh  tests the cargo slot wrapper against a stub cargo; reads no corpus content a build edits
#   not run here: tools/hw-cargo-link-fixtures.sh  tests the cargo slot wrapper's ownership of a pooled target; reads no corpus content a build edits
#   not run here: tools/probe/campaign-drive-fixtures.sh  tests the campaign driver on planted batches; reads no corpus content a build edits
#   not run here: tools/probe/ci-confine-fixtures.sh  tests the recorder's confinement gate with bwrap and sudo taken off the path; reads no corpus content a build edits
#   not run here: tools/probe/try-fixtures.sh  tests the tuning round's verbs on planted trees; reads no corpus content a build edits
#   not run here: tools/repo/fix-fixed-point-fixtures.sh  tests the fixed-point step against a stub engine; this script runs the commit gate itself
#   not run here: tools/repo/id-store-fixtures.sh  tests the identifier claim store's merges in scratch repositories; reads no corpus content a build edits
#   not run here: tools/repo/new-worktree-fixtures.sh  tests the worktree script on scratch repositories; reads no corpus content a build edits
#   not run here: tools/repo/retire-worktree-fixtures.sh  tests the retirement sweep on scratch repositories; reads no corpus content a build edits
#   not run here: tools/run/board-move-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/ci-done-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/disk-free-fixtures.sh  fakes df and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/gh-issue-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/integrate-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/pre-pr-fixtures.sh  tests this script itself; a build that edits it runs it
#   not run here: tools/run/pr-settled-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/queue-done-fixtures.sh  fakes gh and tests a run tool; reads no corpus content a build edits
#   not run here: tools/run/relevance-grade-fixtures.sh  tests a run tool on planted histories and logs; reads no corpus content a build edits
#   not run here: tools/run/rerank-experiment-fixtures.sh  tests a run tool on planted grades; reads no corpus content a build edits
#   not run here: tools/run/run-census-fixtures.sh  tests a run tool on planted transcripts; reads no corpus content a build edits
#   not run here: tools/run/run-dir-fixtures.sh  tests a run tool on scratch run directories; reads no corpus content a build edits
#   not run here: tools/run/shadow-capture-fixtures.sh  tests a run tool on planted shadow logs; reads no corpus content a build edits
#   not run here: tools/run/shadow-mine-fixtures.sh  tests a run tool on planted shadow logs; reads no corpus content a build edits
#   not run here: tools/run/supervise-fixtures.sh  tests the restart loop against a stub parent; reads no corpus content a build edits
#   not run here: tools/run/verify-setup-fixtures.sh  tests a run tool on scratch repositories; reads no corpus content a build edits
#   not run here: tools/run/wait-for-fixtures.sh  tests a run tool on planted conditions; reads no corpus content a build edits
#   not run here: tools/site/fetch-apt-fixtures.sh  serves a release from a local HTTP server; a step of the site deploy job
#   not run here: tools/site/figures-fixtures.sh  runs the site's publish steps on a scratch tree; a step of the site deploy job
#   not run here: tools/site/render-tutorial-fixtures.sh  tests the site's tutorial renderer, which needs Python; a step of the site jobs
#   not run here: tools/site/site-asset-size-fixtures.sh  tests a site checker on planted files; a step of the site jobs
#   not run here: tools/site/site-canonical-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-console-fixtures.sh  tests a site checker that needs a browser; a step of the site jobs
#   not run here: tools/site/site-figures-fixtures.sh  tests the hand-built site pages; a step of the site jobs
#   not run here: tools/site/site-footer-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-fragments-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-links-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-live-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-noindex-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-redirects-fixtures.sh  tests a site checker on planted pages; a step of the site jobs
#   not run here: tools/site/site-review-fixtures.sh  tests a site review tool that needs a browser; a step of the site jobs
#
#     PRE-PR: ok | failed at <step>
#     MERGED: origin/main at <sha>, <n> commits brought in | conflict on <files>
#     BUILT: <engine>
#     GENERATED: ok
#     SUITE: pass | fail
#     FMT: ok | fail
#     CHECK: ok | fail
#     FIXTURES: ok | failed: <names>
#     MOVED: <file>          one per line: what the regenerate and the two blesses changed, the n8n figures included, for the builder to read and commit
#     LOGS: <dir>            one log per step
#
# The logs go under `$CLAUDE_JOB_DIR/tmp/issue-<N>/pre-pr/`, so the tree is
# left with nothing but the files the regenerate moved; `HEADWATER_SCRATCH`
# overrides that root, and a shell outside the harness gets a temporary
# directory. Every cargo command goes through `tools/hw-cargo`, as the run
# policy requires, and the engine is resolved as every other consumer
# resolves it, by `tools/repo/resolve-engine.sh`. For a fixture:
# `HEADWATER_ENGINE` names the engine, `HW_CARGO` the wrapper and
# `HW_PRE_PR_FIXTURES` the fixture list.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
cargo=${HW_CARGO:-$root/tools/hw-cargo}
fixtures=${HW_PRE_PR_FIXTURES:-".claude/agents/fixtures.sh .claude/skills/fixtures.sh .claude/hooks/fixtures.sh tools/repo/developing-fixtures.sh tools/repo/engine-resolver-fixtures.sh tools/repo/collation-fixtures.sh tools/repo/scratch-cleanup-fixtures.sh tools/engine/build-declaration-fixtures.sh tools/probe/probe-record-fixtures.sh tools/probe/campaign-fixtures.sh tools/probe/oracle-fixtures.sh tools/probe/probe-oracle-fixtures.sh tools/engine/engine-readme-fixtures.sh tools/cite/check-citations-fixtures.sh tools/repo/decision-record-fixtures.sh tools/repo/decision-register-fixtures.sh tools/repo/diataxis-facet-fixtures.sh tools/repo/diataxis-fixtures.sh tools/repo/integrations-fixtures.sh tools/repo/library-index-fixtures.sh tools/repo/obligation-register-fixtures.sh tools/repo/readme-fixtures.sh tools/repo/release-guide-fixtures.sh tools/taxonomy/n8n-fixtures.sh"}

usage() {
    sed -n '/^#     sh tools\/run\/pre-pr.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

[ $# -eq 1 ] || usage
case $1 in
    none) tag=run-lessons ;;
    '' | *[!0-9]*) echo "pre-pr: \`$1\` is not an issue number or \`none\`." >&2; exit 2 ;;
    *) tag="issue-$1" ;;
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

if [ -n "${HEADWATER_SCRATCH:-}" ]; then
    logs="$HEADWATER_SCRATCH/$tag/pre-pr"
elif [ -n "${CLAUDE_JOB_DIR:-}" ]; then
    logs="$CLAUDE_JOB_DIR/tmp/$tag/pre-pr"
else
    logs=$(mktemp -d) || exit 1
fi
mkdir -p "$logs" || exit 1

merged='not reached' built='not reached' generated='not reached' suite='not reached' fmt='not reached' check='not reached' fixt='not reached'

# finish <ok|failed at step>: the block, then the exit.
finish() {
    printf 'PRE-PR: %s\n' "$1"
    printf 'MERGED: %s\nBUILT: %s\nGENERATED: %s\nSUITE: %s\nFMT: %s\nCHECK: %s\nFIXTURES: %s\n' \
        "$merged" "$built" "$generated" "$suite" "$fmt" "$check" "$fixt"
    git status --porcelain 2>/dev/null | sed 's/^...//' | while IFS= read -r file; do
        printf 'MOVED: %s\n' "$file"
    done
    printf 'LOGS: %s\n' "$logs"
    case $1 in ok) exit 0 ;; *) exit 1 ;; esac
}

# --- merge -------------------------------------------------------------------
git fetch -q origin > "$logs/fetch.log" 2>&1 || { merged="fetch failed ($logs/fetch.log)"; finish 'failed at fetch'; }
before=$(git rev-parse HEAD)
if ! git merge --no-edit origin/main > "$logs/merge.log" 2>&1; then
    conflicts=$(git diff --name-only --diff-filter=U 2>/dev/null | tr '\n' ' ')
    git merge --abort > /dev/null 2>&1
    merged="conflict on ${conflicts:-see $logs/merge.log}"
    finish 'failed at merge'
fi
brought=$(git rev-list --count "$before..origin/main" 2>/dev/null || echo '?')
merged="origin/main at $(git rev-parse --short origin/main), $brought commits brought in"

# --- format ------------------------------------------------------------------
# First after the merge, because it takes seconds and reads only the source:
# #2088's first pass waited 21 minutes on the suite to fail here in 2 seconds.
if ! sh "$cargo" fmt --manifest-path engine/Cargo.toml --all -- --check > "$logs/fmt.log" 2>&1; then
    fmt="fail ($logs/fmt.log)"
    finish 'failed at fmt'
fi
fmt=ok

# --- build -------------------------------------------------------------------
if ! sh "$cargo" build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked > "$logs/build.log" 2>&1; then
    built="fail ($logs/build.log)"
    finish 'failed at build'
fi
if [ -n "${HEADWATER_ENGINE:-}" ]; then
    engine=$HEADWATER_ENGINE
else
    . "$root/tools/repo/resolve-engine.sh"
    if ! engine=$(hw_resolve_engine_bin "$tree"); then
        built="built, and no engine resolves under $tree/engine/target"
        finish 'failed at build'
    fi
fi
built=$engine

# --- generate ----------------------------------------------------------------
if ! "$engine" generate --root "$tree" > "$logs/generate.log" 2>&1; then
    generated="fail ($logs/generate.log)"
    finish 'failed at generate'
fi
generated=ok

# --- the suite, blessing the recorded fixtures it moves ----------------------
if ! HEADWATER_BLESS=1 sh "$cargo" test --workspace --no-fail-fast --manifest-path engine/Cargo.toml > "$logs/suite.log" 2>&1; then
    suite="fail ($logs/suite.log)"
    finish 'failed at suite'
fi
suite=pass

# --- the commit gate: what pre-push and pre-commit refuse ---------------------
if ! "$engine" generate --check --root "$tree" > "$logs/generate-check.log" 2>&1; then
    check="fail, generate --check ($logs/generate-check.log)"
    finish 'failed at check'
fi
if ! "$engine" check --strict --root "$tree" > "$logs/check.log" 2>&1; then
    check="fail, check --strict ($logs/check.log)"
    finish 'failed at check'
fi
check=ok

# --- the fixture suites CI runs over the tree ---------------------------------
failed=''
for f in $fixtures; do
    [ -f "$tree/$f" ] || continue
    name=$(printf '%s' "$f" | tr '/' '-')
    case $f in
        # Blessed like the engine's recorded fixtures: it writes the n8n figures
        # from the run, and the files it wrote show on `MOVED:` (#2165).
        tools/taxonomy/n8n-fixtures.sh) HEADWATER_BLESS=1 sh "$tree/$f" > "$logs/$name.log" 2>&1 || failed="$failed $f" ;;
        *) sh "$tree/$f" > "$logs/$name.log" 2>&1 || failed="$failed $f" ;;
    esac
done
if [ -n "$failed" ]; then
    fixt="failed:$failed"
    finish 'failed at fixtures'
fi
fixt=ok

finish ok
