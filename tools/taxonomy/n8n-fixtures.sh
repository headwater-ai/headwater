#!/bin/sh
# The three n8n fixture READMEs print a recipe and then state what it reports. This runs it.
#
# `docs/taxonomies/design-spec/fixtures/n8n/`, `.../standards-spec/fixtures/n8n/`
# and `.../diataxis-site/fixtures/n8n/` each type a real corpus of the n8n
# monorepo at one pin. Each carries a *How to run this corpus* block and a
# *What a run reports* paragraph, and every number in the second is a claim
# about this engine copied into prose. Prose does not re-derive.
#
# It went stale unseen. All three recipes refused at `headwater taxonomy
# resolve` for four minor versions of the vendored package, because a fixture
# pinned `headwater/standard` at a version `packages/` no longer carried, and
# `docs/taxonomies/**` is outside this repository's own corpus so no check read
# either scalar. The published pages named commands that could not run.
#
# `tools/taxonomy/drive_n8n.py` reads the commands out of each README, runs them
# verbatim against a scratch root, and diffs each figure against the block the
# README prints. It carries no second copy of any number.
#
# It blocks in CI, and it holds six arms a green run cannot show you: the
# count of corpora it found, an edited figure that must fail it naming the file
# and both values, a version pin the vendored package does not carry, and a
# check-instance count stated outside *What a run reports*, where nothing diffs
# it, which must fail it naming the file and the line (#1452). That arm also
# covers `docs/evaluations/n8n-worked-example.md`, which restates the three
# corpora and has no section this job diffs, so any count on it fails the job.
# The fifth: the evaluation's figures are held against the README each one
# restates, so a design-spec figure on it that differs from the README must
# fail the job naming the line and both values, and a README whose figures it
# cannot read must fail it naming the README (#1568). The sixth: a bless
# round trip, in which a write over planted wrong figures must give the same
# bytes as a write over the page as it stands, and a figure whose sentence
# would have to change must be refused naming the file and the figure (#2165).
#
# `HEADWATER_BLESS=1 sh tools/taxonomy/n8n-fixtures.sh` re-records the figures
# rather than leaving a person to retype them: it writes each held figure of the
# three READMEs from the run and each held figure of the evaluation from the
# READMEs, prints each change as `old -> new`, and then holds every arm over the
# written files. It exits 2 under `CI`. Without `HEADWATER_BLESS` it writes
# nothing inside this checkout: every scratch root is under a temporary
# directory, and the directory is removed at the end.
# The engine this suite drives, resolved the way `tools/repo/resolve-engine.sh`
# resolves it: either profile counts and the newer answers, `HEADWATER_BIN`
# still overrides both. This suite read the `release` path alone until #647,
# so a worktree built the way the build order tells a session to build it —
# `--profile dev-release` and not `--release` — had no `release` binary and
# this suite reported "no engine" against a real one sitting beside it.
set -eu

root=$(git rev-parse --show-toplevel 2>/dev/null || pwd)
. "$root/tools/repo/resolve-engine.sh"
bin=${HEADWATER_BIN:-}
if [ -z "$bin" ]; then
  bin=$(hw_resolve_engine_bin "$root") || bin=
fi

if [ -z "$bin" ] || [ ! -x "$bin" ]; then
  echo "n8n fixtures:" >&2
  hw_resolve_engine_missing_message "$root" >&2
  exit 1
fi

HEADWATER_BIN=$bin exec python3 "$root/tools/taxonomy/drive_n8n.py" "$root"
