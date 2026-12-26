#!/bin/sh
# What holds the commit gate and the producer under it.
#
# The check layer (docs/spec/check-layer.md) refuses a check that ships with no failing fixture, and the reason
# carries to a gate: a gate that has refused nothing is a gate nobody has seen
# work. Every refusal below is provoked on purpose, and so is every pass, because
# a gate that refuses everything is as useless as one that refuses nothing.
#
# Run it from anywhere:
#     sh .githooks/fixtures.sh
#
# # It runs over this corpus and not over a fixture tree
#
# `lifecycle.transition.not_permitted` reads the lifecycle regime a kind binds,
# and this repository binds two. A fixture taxonomy would test the rule, which
# `engine/crates/check/tests/` already does. What has never been tested is the
# path from a commit of *this* repository to that rule, so the tree below is
# this one: every tracked and untracked file, copied into a scratch repository
# whose one commit is the corpus as it stands. The prior version a case reads is
# then a real `HEAD` of a real git repository.
#
# The built engine is copied in rather than found, because the hook reads
# `engine/target/release/headwater` under the root git reports, and the scratch
# repository has its own root. `engine/target/` is ignored there, as it is here.
#
# It needs a built engine and it says so and stops when there is none. It writes
# only under a temporary directory, and it removes it on an interrupt.

set -u

root=$(cd "$(dirname "$0")/.." && pwd)

# Either profile builds the engine this suite stages into its scratch
# repository, and the newer answers. That is the rule the gate beside this file
# states for itself, and it is written out here rather than sourced from
# `.claude/hooks/lib.local.sh`: this suite drives a git hook, which is the half of
# this repository that answers to no harness, and reaching into `.claude/` for
# it would make the git side depend on the harness side.
#
# It named the `release` path alone, which mattered once this repository started
# telling a session to build `--profile dev-release`. A worktree with only that
# binary ran nothing here and said the engine was missing.
release_engine="$root/engine/target/release/headwater"
dev_release_engine="$root/engine/target/dev-release/headwater"
engine=$release_engine
if [ -x "$dev_release_engine" ] && { [ ! -x "$engine" ] || [ "$dev_release_engine" -nt "$engine" ]; }; then
    engine=$dev_release_engine
fi

if [ ! -x "$engine" ]; then
    echo "no built engine of either profile, so nothing here can run."
    echo "  cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked"
    exit 1
fi

scratch=$(mktemp -d) || exit 1
# The producer writes outside the repository it describes, which is what the
# hook does with `mktemp -d`. A holding directory inside the tree would be an
# untracked file, which this producer correctly names as one the change adds.
hold=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch" "$hold"' EXIT HUP INT TERM

git -C "$root" ls-files -co --exclude-standard -z \
    | tar -C "$root" --null -T - -cf - \
    | tar -C "$scratch" -xf - || exit 1
mkdir -p "$scratch/engine/target/release"
cp "$engine" "$scratch/engine/target/release/headwater"
(
    cd "$scratch" || exit 1
    git init -q
    git add -A
    git -c user.name=fixtures -c user.email=fixtures@invalid commit -qm "the corpus as it stands" --no-verify
) || exit 1

passed=0
failed=0

# The two documents these cases move, named once. The first is seeded to
# `draft`, which admits `current` and `deprecated` and not `discharged`. The
# second stands at `discharged`, which the `obligation` regime gives no exit at
# all.
draft="docs/obligations/0126-every-asserted-document-carries-the-freshness-date-that-spec-3-says-it-cannot.md"
terminal="docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md"

reset() {
    git -C "$scratch" reset -q --hard HEAD
    git -C "$scratch" clean -qfd
    # The staged binary was built from the sources this commit holds, so it is
    # the newest thing under `engine/` in a reset tree. Say so, because `git
    # reset --hard` writes a restored file with the mtime of the reset: the
    # cases that append to and remove `engine/crates/check/src/change.rs` above
    # leave that file dated after the binary, and the figures clause now reads
    # exactly that mtime question. Without this line every clause below the
    # first of those would meet the refusal that clause plants.
    touch "$scratch/engine/target/release/headwater"
}

move() {
    file=$scratch/$1
    from=$2
    to=$3
    sed -i "s/^status: $from\$/status: $to/" "$file"
    grep -q "^status: $to\$" "$file" || {
        printf 'FAIL setup: %s did not move from %s to %s\n' "$1" "$from" "$to"
        exit 1
    }
}

# No document of this corpus stands at `draft`. HW-DR-0052 rules that an author
# writes the state a document will hold once the branch lands, so a merged
# document stands at `current` and the population these cases used to borrow
# from is empty. The producer reads the prior state out of `HEAD`, so a case
# that moves a document away from `draft` needs a committed `draft` version.
# This commits one, which is what the cases below were always really asking for.
seed_draft() {
    sed -i "s/^status: current\$/status: draft/" "$scratch/$draft"
    grep -q '^status: draft$' "$scratch/$draft" || {
        printf 'FAIL setup: %s did not seed to draft\n' "$draft"
        exit 1
    }
    git -C "$scratch" -c user.name=fixtures -c user.email=fixtures@invalid \
        commit -qam "seed a draft version" --no-verify
}

# Run the commit gate in the scratch repository, the way git runs it.
gate() {
    (cd "$scratch" && sh .githooks/pre-commit 2>&1)
}

# Run the producer alone, and print the manifest it wrote.
produce() {
    rm -rf "$hold/out" "$hold/why"
    (cd "$scratch" && sh .githooks/change-manifest "$1" "$hold/out" >/dev/null 2>"$hold/why")
}

# The text match is over the words and not over the line breaks.
#
# `headwater check` lays its report out at 80 columns, so a finding message this
# engine composed as one sentence reaches a reader over two or three lines, and
# an expectation written here as one string would span a fold point. Both sides
# have every whitespace run squeezed to one space before they are compared, so a
# case states what the gate says and never where the fill broke it. The failure
# message prints the output as it arrived.
judge() {
    name=$1 want_status=$2 got_status=$3 want_text=$4 got_text=$5
    if [ "$got_status" -ne "$want_status" ]; then
        printf 'FAIL %s\n  expected exit %s, got %s:\n%s\n' "$name" "$want_status" "$got_status" "$got_text"
        failed=$((failed + 1))
        return
    fi
    flat_want=$(printf '%s' "$want_text" | tr -s '[:space:]' ' ')
    flat_got=$(printf '%s' "$got_text" | tr -s '[:space:]' ' ')
    case $want_text in
        "") ;;
        *)
            case $flat_got in
                *"$flat_want"*) ;;
                *)
                    printf 'FAIL %s\n  expected output to hold: %s\n  got:\n%s\n' "$name" "$want_text" "$got_text"
                    failed=$((failed + 1))
                    return
                    ;;
            esac
            ;;
    esac
    printf 'ok   %s\n' "$name"
    passed=$((passed + 1))
}

# The other half of `judge`: what the output must *not* hold. A case that reads
# "this rule did not fire" cannot be written as an exit status once a second
# rule reads the same tree, because both refusals exit 1 and the status can no
# longer tell them apart.
refute() {
    name=$1 want_absent=$2 got_text=$3
    flat_absent=$(printf '%s' "$want_absent" | tr -s '[:space:]' ' ')
    flat_got=$(printf '%s' "$got_text" | tr -s '[:space:]' ' ')
    case $flat_got in
        *"$flat_absent"*)
            printf 'FAIL %s\n  expected output not to hold: %s\n  got:\n%s\n' "$name" "$want_absent" "$got_text"
            failed=$((failed + 1))
            ;;
        *)
            printf 'ok   %s\n' "$name"
            passed=$((passed + 1))
            ;;
    esac
}

printf '# the gate, over this corpus\n'

reset
seed_draft
move "$draft" draft discharged
out=$(gate); status=$?
judge 'a movement the regime does not admit is refused at the commit' 1 "$status" \
    'lifecycle.transition.not_permitted (OB-LIFE-1): HW-OBL-0126 moved from `draft` to `discharged`' "$out"

# The instrument, and it is the whole reason the case above means anything. The
# same tree, the same engine, and no manifest: the rule reports a skip and the
# gate exits 0. So the refusal above comes from the producer and from nothing
# else in the tree.
out=$(cd "$scratch" && ./engine/target/release/headwater check --strict 2>&1); status=$?
judge 'the same tree with no change described is not refused, and says why' 0 "$status" \
    '' "$out"
out=$(cd "$scratch" && ./engine/target/release/headwater check 2>/dev/null); status=$?
judge 'and the instance reports the reason rather than a pass' 0 "$status" \
    'change-scoped-only' "$out"

reset
seed_draft
move "$draft" draft current
out=$(gate); status=$?
judge 'the same document moved to a state the regime admits passes' 0 "$status" '' "$out"

reset
move "$terminal" discharged current
out=$(gate); status=$?
judge 'a movement out of a terminal state is refused' 1 "$status" \
    'lifecycle.transition.not_permitted' "$out"

reset
seed_draft
git -C "$scratch" mv "$draft" "docs/obligations/0126-renamed.md" >/dev/null 2>&1
move "docs/obligations/0126-renamed.md" draft discharged
out=$(gate); status=$?
judge 'a renamed document is read against the version at the path it left' 1 "$status" \
    'moved from `draft` to `discharged`' "$out"

# An engine outside the range the corpus asks for fails a strict run with no
# finding at all, so the engine's own line is the only reason the commit is
# refused, and the gate prints it (#1600). The range still overlaps the
# package's `requires_engine`, so the resolve succeeds.
reset
sed -i 's/^engine: .*$/engine: ">=1.9 <2"/' "$scratch/.headwater/taxonomy.yml"
grep -q '^engine: ">=1.9 <2"$' "$scratch/.headwater/taxonomy.yml" || {
    printf 'FAIL setup: the corpus engine range did not move\n'
    exit 1
}
"$scratch/engine/target/release/headwater" taxonomy resolve --root "$scratch" >/dev/null 2>&1 || {
    printf 'FAIL setup: the moved range did not resolve\n'
    exit 1
}
out=$(gate); status=$?
judge 'an engine outside the corpus range is named when the gate refuses' 1 "$status" \
    'this corpus asks for engine ">=1.9 <2"' "$out"

printf '# the producer, and the arms with nothing in them\n'

reset
produce HEAD
out=$(cd "$scratch" && ./engine/target/release/headwater check --change "$hold/out/manifest" 2>/dev/null); status=$?
judge 'a tree that moved nothing is a change that names nothing' 0 "$status" \
    'a change was read: 0 documents named, 0 added, 0 with a prior version' "$out"

reset
printf '\n// one line nothing governs\n' >> "$scratch/engine/crates/check/src/change.rs"
produce HEAD
out=$(cd "$scratch" && ./engine/target/release/headwater check --change "$hold/out/manifest" 2>/dev/null); status=$?
judge 'a change that carries no document of the corpus names what it carried' 0 "$status" \
    'engine/crates/check/src/change.rs' "$out"

reset
printf -- '---\nid: X\n---\n' > "$scratch/docs/obligations/9999-untracked.md"
produce HEAD
out=$(grep -c '^added	docs/obligations/9999-untracked.md$' "$hold/out/manifest")
judge 'a file the index does not hold is named as one the change adds' 0 $? "1" "$out"

reset
git -C "$scratch" rm -q "$terminal"
produce HEAD
out=$(cd "$scratch" && ./engine/target/release/headwater check --change "$hold/out/manifest" 2>/dev/null); status=$?
judge 'a document the change deleted is named, and the report says no row holds it' 0 "$status" \
    "$terminal" "$out"

printf '# a document that left, and the three departures that are not one\n'

# The gate rather than the verb, because this is the moment the rule exists
# for. `$terminal` stands at `discharged`, which the `obligation` regime gives
# no exit, and that regime declares `retain_terminal: true`.
reset
git -C "$scratch" rm -q "$terminal"
out=$(gate); status=$?
judge 'deleting a document at a terminal state of a retaining regime is refused' 1 "$status" \
    'lifecycle.deletion.not_permitted (OB-LIFE-4): HW-OBL-0117 stood at `discharged`' "$out"

# The instrument, on the terms the transition case above states. The same tree,
# the same engine, and no manifest: the rule reports a skip and the gate exits
# 0. So the refusal above comes from the producer and from nothing else.
out=$(cd "$scratch" && ./engine/target/release/headwater check --strict 2>&1); status=$?
refute 'the same deletion with no change described is not a deletion finding' \
    'lifecycle.deletion.not_permitted (OB-LIFE-4)' "$out"
# What the run does refuse is the other thing a deletion does to a corpus. Nine
# documents cite this one by path, and `link.path.unresolved` reads the tree
# rather than the manifest, so it fires with no change described at all.
judge 'and the citations it leaves dead are refused whatever the manifest says' 1 "$status" \
    'link.path.unresolved (OB-LINK-2)' "$out"

# The same file, moved rather than removed. Git reports a rename as one path
# with a prior version, the census holds a row where it arrived, and the entry
# binds. A rule that read a `prior` line as a departure refuses this.
reset
git -C "$scratch" mv "$terminal" "docs/obligations/0117-renamed.md" >/dev/null 2>&1
out=$(gate); status=$?
refute 'the same document renamed at the same state is not a deletion' \
    'lifecycle.deletion.not_permitted (OB-LIFE-4)' "$out"
# A rename is where the path rule earns its place. The document is still here
# and still stands where it stood, and every prose link that named it by its old
# path now names nothing.
judge 'and the rename is what the path rule refuses' 1 "$status" \
    'link.path.unresolved (OB-LINK-2)' "$out"

# A document that never reached a terminal state. `$draft` opens at `draft`,
# which reaches `current` and `deprecated`, so nothing about it is retained.
reset
git -C "$scratch" rm -q "$draft"
out=$(cd "$scratch" && sh .githooks/pre-commit 2>&1); status=$?
refute 'deleting a document that stands at no terminal state is not a deletion finding' \
    'lifecycle.deletion.not_permitted (OB-LIFE-4)' "$out"
judge 'and its dead citations are refused, as they are for any document' 1 "$status" \
    'link.path.unresolved (OB-LINK-2)' "$out"

# A file that is no document of this corpus. Its prior version does not parse as
# one, so nothing is held against a regime.
reset
git -C "$scratch" rm -q "engine/crates/check/src/change.rs"
out=$(gate); status=$?
judge 'deleting a file that is no document of this corpus is not refused' 0 "$status" '' "$out"

# The scope ratchet reads what the commit adds (#1573). An untracked file is no
# addition of the commit, so a scratch file under `tools/**` beside a staged
# edit does not refuse it. The gate passes `--tracked-only` to the producer for
# this, and without it the untracked file is named `added` and refused.
reset
printf '# an edit\n' >> "$scratch/tools/hw-cargo"
git -C "$scratch" add tools/hw-cargo
printf '#!/bin/sh\n' > "$scratch/tools/zz-untracked.sh"
out=$(gate); status=$?
judge 'an untracked ungoverned file beside a staged edit does not refuse the commit' 0 "$status" '' "$out"
refute 'and the scope ratchet names no untracked file' 'relation.scope.ungoverned' "$out"

# The same file staged is an addition of the commit, and no edge reaches it.
reset
printf '#!/bin/sh\n' > "$scratch/tools/zz-staged.sh"
git -C "$scratch" add tools/zz-staged.sh
out=$(gate); status=$?
judge 'a staged ungoverned file in the governed scope refuses the commit' 1 "$status" \
    'tools/zz-staged.sh:0:0 relation.scope.ungoverned blocked by CT-REL-12' "$out"

reset
produce "0000000000000000000000000000000000000000"
status=$?
judge 'a base revision this clone does not hold is refused rather than skipped' 1 "$status" \
    'does not hold' "$(cat "$hold/why")"

reset
touch "$scratch/a$(printf '\t')b.md"
produce HEAD
status=$?
judge 'a path a manifest line cannot carry is refused before it is written' 1 "$status" \
    'holds a tab' "$(cat "$hold/why")"

printf '# the deployed site, which no engine reads\n'

# `site/` is what Cloudflare serves as https://headwater.tools/, with no build
# step, so the bytes a commit removes from it are the bytes that go off the air.
# The clause that refuses them sits above the engine check in the hook and reads
# the index rather than the working tree, so every case below stages its change.
#
# The file the refusal case below removes is `site/_headers`, and any file
# under `site/` would serve for it, because this clause sits above the engine
# check and refuses before a relation is read.
#
# The choice that has to be measured is the escape-hatch case further down,
# which asserts exit 0 and so needs a path that no relation of this corpus
# names. HW-DR-0037 declares `governs` over the eight pages it names and
# HW-DR-0047 declares it over `site/_headers`, so removing any of those nine
# raises `relation.target.unresolved` whatever this clause decides.
reset
git -C "$scratch" rm -q site/_headers
out=$(gate); status=$?
judge 'a commit that removes a file from the deployed site is refused' 1 "$status" \
    'deletes a file from `site/`' "$out"

# The instrument. Without it the case above only proves the gate refuses
# something about `site/`, rather than a deletion in particular.
reset
printf '\n<!-- a hand edit of the deployed site -->\n' >> "$scratch/site/index.html"
git -C "$scratch" add site/index.html
out=$(gate); status=$?
judge 'a hand edit of a page of the deployed site is not refused' 0 "$status" '' "$out"

reset
printf '<p>a new page</p>\n' > "$scratch/site/about.html"
git -C "$scratch" add site/about.html
out=$(gate); status=$?
judge 'a page added to the deployed site by hand is not refused' 0 "$status" '' "$out"

# An escape hatch nobody has watched work is an escape hatch nobody knows works.
#
# The case needs a page of the deployed site that no document of this corpus
# declares `governs` over, because a governed path is refused a second time by
# a rule the engine already runs — which is the case below. So the path is
# stated as a measurement rather than as a constant, the same way the width
# boundary further down is. This case named `site/_headers` until HW-DR-0047
# declared a `governs` edge onto it, and the suite then failed here saying
# nothing about why.
hatch="site/llms.txt"
reset
governed=$(grep -rl "^    - $hatch\$" "$scratch/docs" 2>/dev/null | tr '\n' ' ')
[ -n "$governed" ] || governed=ungoverned
judge 'the escape-hatch case still names a page no document governs' 0 0 \
    'ungoverned' "$governed (declares \`governs\` over $hatch)"

# `HEADWATER_SKIP_CRAWLER_CHECK` is set here and nowhere else in this block,
# and the reason is a collision worth stating rather than working around. The
# only files no document governs are `site/llms.txt`, `site/robots.txt` and
# `site/sitemap.xml`, because HW-DR-0037 governs every hand-built page by name.
# Those three are also exactly the three the crawler clause protects, since
# each is derived from the pages beside them. So the file this case needs and
# the files that clause guards are the same files, and there is no fourth one
# to pick. This case is about the site-delete clause, so it declares which
# clause it is testing and lets the other one alone. The crawler clause has
# its own cases below.
git -C "$scratch" rm -q "$hatch"
out=$(cd "$scratch" && HEADWATER_ALLOW_SITE_DELETE=1 HEADWATER_SKIP_CRAWLER_CHECK=1 \
    sh .githooks/pre-commit 2>&1); status=$?
judge 'the same removal with the named variable set is allowed through' 0 "$status" '' "$out"

# The crawler clause. `site/llms.txt`, `site/robots.txt` and `site/sitemap.xml`
# are derived from the title, the description and the path of every page under
# `site/`, and a retitled page makes them stale with nothing else to notice.
# That happened once, in `0219db3`, fourteen minutes after the first two files
# were introduced, and cost a second commit and issue #443 to repair.
reset
sed -i 's|<title>|<title>RETITLED |' "$scratch/site/proof/index.html"
out=$(gate); status=$?
judge 'a retitled page whose crawler files are stale is refused' 1 "$status" \
    'no longer matches the' "$out"
judge 'and the refusal names the line that moved' 1 "$status" \
    'RETITLED' "$out"
judge 'and it names the command that repairs it' 1 "$status" \
    'sh tools/site/refresh-crawler-files.sh' "$out"

# The sitemap joined the derived files in #554, and it is the one of the three
# that a retitle does not move: a title is not a URL. So the case that holds it
# adds a page instead of retitling one. The clause reads the working tree
# rather than the index, which is why nothing is staged here and why the case
# above stages nothing either. The sitemap #535 committed listed seven URLs
# where `site/` already held eight pages, and this is that drift refused.
reset
mkdir -p "$scratch/site/about"
cat > "$scratch/site/about/index.html" <<'HTML'
<title>About</title>
<meta name="description" content="A page added to hold the sitemap case.">
HTML
out=$(gate); status=$?
judge 'a page added under site/ whose sitemap is stale is refused' 1 "$status" \
    'site/sitemap.xml' "$out"
judge 'and the refusal names the URL the sitemap is missing' 1 "$status" \
    'https://headwater.tools/about/' "$out"

reset
sed -i 's|<title>|<title>RETITLED |' "$scratch/site/proof/index.html"
out=$(cd "$scratch" && HEADWATER_SKIP_CRAWLER_CHECK=1 sh .githooks/pre-commit 2>&1); status=$?
judge 'and the named variable releases that one clause' 0 "$status" '' "$out"

# What the variable releases, and what it does not. It lifts this clause and
# nothing else, so a page that a document of this corpus declares `governs`
# over is refused a second time, by a rule the engine already runs. Nobody
# designed that pairing and it is worth a case, because it is the reason the
# case above measures for an ungoverned page rather than naming any page.
reset
git -C "$scratch" rm -q site/index.html
out=$(cd "$scratch" && HEADWATER_ALLOW_SITE_DELETE=1 sh .githooks/pre-commit 2>&1); status=$?
judge 'the variable releases this clause and not the rule that reads a governed path' 1 "$status" \
    'relation.target.unresolved' "$out"

# The token clause. `tools/site/site-tokens.css` is the one copy of the visual
# register, and each hand-built page carries it between two markers. Before
# HW-DR-0050 every page carried its own copy of the six color tokens, and four
# of the eight had drifted to a seventh the other four did not declare. The
# case edits a value inside a page's block, which is the drift with no other
# witness: a title is unchanged, so the crawler clause above passes and this
# one is what refuses.
reset
sed -i 's|--accent: #1d5c54|--accent: #b30000|' "$scratch/site/proof/index.html"
out=$(gate); status=$?
judge 'a page whose visual register was edited by hand is refused' 1 "$status" \
    'disagrees with' "$out"
judge 'and the refusal names the page that moved' 1 "$status" \
    'site/proof/index.html' "$out"
judge 'and it names the command that repairs it' 1 "$status" \
    'sh tools/site/refresh-site-tokens.sh' "$out"

# A page with no marker pair is refused rather than skipped, which is the half
# of the clause a stale-block case cannot reach. A ninth page that opted out of
# the shared register would do it by carrying no marker, so a silent skip is
# what would let one through. `HEADWATER_SKIP_CRAWLER_CHECK` is set for the
# same reason the site-delete cases above set it: adding a page necessarily
# stales the crawler files, that clause runs first, and this case is about this
# clause.
reset
mkdir -p "$scratch/site/unmarked"
cat > "$scratch/site/unmarked/index.html" <<'HTML'
<title>Unmarked</title>
<meta name="description" content="A page added with no visual register markers.">
<style>
  body { background: rebeccapurple; }
</style>
HTML
out=$(cd "$scratch" && HEADWATER_SKIP_CRAWLER_CHECK=1 sh .githooks/pre-commit 2>&1); status=$?
judge 'a page added under site/ with no register markers is refused' 1 "$status" \
    'no marker pair in site/unmarked/index.html' "$out"

reset
sed -i 's|--accent: #1d5c54|--accent: #b30000|' "$scratch/site/proof/index.html"
out=$(cd "$scratch" && HEADWATER_SKIP_TOKEN_CHECK=1 sh .githooks/pre-commit 2>&1); status=$?
judge 'and the named variable releases that one clause' 0 "$status" '' "$out"

# The footer, which the same clause holds. `tools/site/site-footer.html` is the
# one copy of the footer every page of the site carries. Before it the landing
# page split its links into the generated corpus and the hand-built site, seven
# pages carried a flat list and the generated half a third, and nothing compared
# them. The first case removes a link from one hand-built page. The second
# removes one from the generated template, which is the half the first arm of
# the script never reads.
reset
sed -i '/<a href="\/glossary\/">Glossary<\/a>/d' "$scratch/site/proof/index.html"
out=$(gate); status=$?
judge 'a page whose footer was edited by hand is refused' 1 "$status" \
    'stale site/proof/index.html (its footer block disagrees with tools/site/site-footer.html)' "$out"

reset
sed -i '/<a href="\/glossary\/">Glossary<\/a>/d' "$scratch/mkdocs/overrides/main.html"
out=$(gate); status=$?
judge 'and so is the generated template, which carries the same footer' 1 "$status" \
    'stale mkdocs/overrides/main.html (its footer block disagrees with tools/site/site-footer.html)' "$out"

reset
sed -i 's|  .footgroups { display: flex; gap: 2.5rem;|  .footgroups { display: flex; gap: 9rem;|' "$scratch/mkdocs/overrides/css/headwater.css"
out=$(gate); status=$?
judge 'and so are the styles of the footer, which have one copy of their own' 1 "$status" \
    'stale mkdocs/overrides/css/headwater.css (its footer block disagrees with tools/site/site-footer.css)' "$out"

# A finding whose location line lands on the width boundary, printed whole.
#
# #340 lays the report out at 80 columns, and the fill leaves a line alone when
# its opening word leaves no room for the word after it. A finding's location
# line is `<path>:<line>:<column> <severity>`, so where the path is long enough
# that the opening word *reaches* 80 without passing it, a fill that asked only
# whether the first word passed the width would put the severity on a line of
# its own. The hook then reads that bare `error` as the header of a new finding
# and drops the rule line and the `fix:` line under the real one, and a refused
# commit says a commit was refused and nothing about why.
#
# The case is stated as a measurement rather than as a path. `boundary` is a
# document of this corpus whose location line sits in that band today, and the
# band judge below fails loudly if it stops sitting there — a case that quietly
# left the band would go on passing while measuring nothing, which is exactly how
# this defect survived a full suite once.
boundary="docs/decisions/0041-q41-whether-vale-becomes-a-declared-regime-backend.md"

reset
# A British spelling is an error-severity finding whose remediation is mechanical.
printf '\nThe behaviour of this sentence is deliberately wrong.\n' >> "$scratch/$boundary"

# The opening word of the location line, at its indent of two. In the band when
# it reaches the width without passing it: a five-character severity then cannot
# join it, and 74 is the width less that severity and its space.
#
# The line is selected by the rule of its finding and not by its place in the
# report. The first line that names the document belongs to whichever finding
# sorts first, and a new rule put a warning at `:25:818` ahead of this one: the
# case then measured an 82-column word of a finding it never made. So the awk
# keeps the location line of this document, and prints its width only when the
# rule line under it is the spelling rule. A bare severity word between the two
# is the defect itself, and it is passed over so that the judges below name it.
spelling_width() {
    awk -v b="$boundary:" '
        index($1, b) == 1 { loc = $1; next }
        loc != "" && NF >= 1 && NF <= 2 { next }
        loc != "" && index($0, "language.controlled.not_met") { print 2 + length(loc); exit }
        { loc = "" }'
}
opening=$(cd "$scratch" && ./engine/target/release/headwater check --root . 2>/dev/null | spelling_width)
[ -n "$opening" ] || opening=0

# The selection itself, on three reports written by hand, because the corpus
# has one report to give and each clause of the awk needs one that breaks it.
# A finding of another rule on this document, and then the spelling rule on
# another document: nothing of this document is the spelling rule.
got=$(printf '  %s:25:818 ▲ warn\n    voice.forbidden_construction (OB-VOICE-1): x\n\n  docs/other.md:3:1 ✗ error\n    language.controlled.not_met (OB-LANG-1): y\n' "$boundary" | spelling_width)
judge 'the measurement takes no line of a finding that another rule made' 0 0 \
    'width=;' "width=$got;"
# Both findings on this document, the other rule first, as the report sorts them.
got=$(printf '  %s:25:818 ▲ warn\n    voice.forbidden_construction (OB-VOICE-1): x\n\n  %s:49:1 ✗ error\n    language.controlled.not_met (OB-LANG-1): y\n' "$boundary" "$boundary" | spelling_width)
judge 'and it takes the line of the spelling finding when another finding sorts first' 0 0 \
    'width=80;' "width=$got;"
# The defect: the severity on a line of its own under the location.
got=$(printf '  %s:49:1 ✗\n  error\n    language.controlled.not_met (OB-LANG-1): y\n' "$boundary" | spelling_width)
judge 'and a severity on a line of its own does not hide the line from it' 0 0 \
    'width=80;' "width=$got;"
# The same defect as the engine printed it: the mark and the severity together
# on the line under the location, two words and not one.
got=$(printf '  %s:49:1\n    ✗ error\n    language.controlled.not_met (OB-LANG-1): y\n' "$boundary" | spelling_width)
judge 'and nor does a mark and a severity on the line under it' 0 0 \
    'width=80;' "width=$got;"
# Two findings of the spelling rule on this document: one width, the first.
got=$(printf '  %s:49:1 ✗ error\n    language.controlled.not_met (OB-LANG-1): y\n\n  %s:51:10 ✗ error\n    language.controlled.not_met (OB-LANG-1): z\n' "$boundary" "$boundary" | spelling_width)
judge 'and it prints one width when the rule has two findings on the document' 0 0 \
    'width=80;' "width=$got;"
# Two location lines of this document with no line between them, a shape the
# engine does not print today: the rule line belongs to the one above it.
got=$(printf '  %s:25:818 ▲ warn\n  %s:49:1 ✗ error\n    language.controlled.not_met (OB-LANG-1): y\n' "$boundary" "$boundary" | spelling_width)
judge 'and a rule line belongs to the location line nearest above it' 0 0 \
    'width=80;' "width=$got;"
band=no
[ "$opening" -gt 74 ] && [ "$opening" -le 80 ] && band=yes
judge 'the boundary case still sits on the width boundary it was chosen for' 0 0 \
    'yes' "$band (the opening word of $boundary is $opening columns, and the band is 75 to 80)"

out=$(gate); status=$?
judge 'a finding whose location line lands on the width boundary is refused' 1 "$status" \
    'language.controlled.not_met' "$out"
judge 'and the hook prints the location and the severity on one line' 1 "$status" \
    "$boundary:49:1 ✗ error" "$out"
judge 'and the whole message under it, not the first line of it' 1 "$status" \
    'and this sentence writes `behaviour`' "$out"
judge 'and the fix line, which is the last line of the finding' 1 "$status" \
    'fix (mechanical): write `behavior`' "$out"
# The severity never reaches a line of its own. `judge` matches on flattened
# whitespace, so this asks the raw output directly.
alone=no
printf '%s\n' "$out" | grep -qE '^[[:space:]]+error[[:space:]]*$' && alone=yes
judge 'and no line of the refusal is a bare severity word' 0 0 'no' "$alone"

reset

# --- the merge driver for a derived artifact ---------------------------------
#
# Four cases, and the third is the one worth having. It records a limitation
# rather than a behavior, and it is the limitation that the design of the census
# record rests on: no attribute in this file reaches two branches that write the
# same value, because git compares blobs before it selects a merge strategy, and
# two identical blobs need no merge at all. A reader who assumes otherwise will
# put a fold back into a recorded fixture and believe an attribute covers it.
#
# These run in their own repository. The corpus scratch above has one commit and
# no branch to merge, and giving it one would make every case above read a tree
# that a merge had touched.

merges=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch" "$hold" "$merges" "${worktree:-}"' EXIT HUP INT TERM

# One repository, two branches, and an edit on each. `same` decides whether the
# two branches write the same value or different ones.
build_merge_repo() {
    attribute=$1
    same=$2
    rm -rf "$merges/repo"
    mkdir -p "$merges/repo/engine/crates/lock/fixtures" "$merges/repo/.githooks"
    cp "$root/.githooks/merge-regenerate" "$merges/repo/.githooks/"
    chmod +x "$merges/repo/.githooks/merge-regenerate"
    (
        cd "$merges/repo" || exit 1
        git init -q .
        git config user.name fixtures
        git config user.email fixtures@invalid
        git config merge.headwater-regenerate.name "regenerate a derived artifact"
        git config merge.headwater-regenerate.driver ".githooks/merge-regenerate %O %A %B %P"
        [ -n "$attribute" ] && printf '%s\n' "$attribute" > .gitattributes
        printf '386 seen\nrule.one\n' > engine/crates/lock/fixtures/corpus.lock
        git add -A
        git commit -qm base --no-verify
        git branch other
        sed -i '1s/386/387/' engine/crates/lock/fixtures/corpus.lock
        git commit -qam "this branch adds a document" --no-verify
        git checkout -q other
        if [ "$same" = same ]; then
            sed -i '1s/386/387/' engine/crates/lock/fixtures/corpus.lock
        else
            sed -i '1s/386/999/' engine/crates/lock/fixtures/corpus.lock
        fi
        git commit -qam "the other branch adds a different document" --no-verify
        git checkout -q -
    ) >/dev/null 2>&1
}

# Merge, and report the exit status and everything the merge printed.
attempt_merge() {
    (cd "$merges/repo" && git merge other -m merged 2>&1)
}

covered='engine/crates/lock/fixtures/corpus.lock merge=headwater-regenerate'

build_merge_repo "$covered" different
out=$(attempt_merge); status=$?
judge 'a covered artifact whose two sides differ is refused' 1 "$status" \
    'is a derived artifact, and this merge did not reconcile it' "$out"
judge 'and the refusal names the command that regenerates it' 1 "$status" \
    'HEADWATER_BLESS=1 cargo test -p headwater-lock --test fixtures --manifest-path' "$out"
# A driver owns the content of the file it refuses, so git writes no markers.
# A generated artifact with conflict markers in it is not readable by the tool
# that reads it, which is why this matters enough to assert.
markers=$(grep -c '<<<<<<<' "$merges/repo/engine/crates/lock/fixtures/corpus.lock" 2>/dev/null || echo 0)
judge 'and it leaves no conflict marker in the artifact' 0 0 '0' "$markers"

# The command the refusal names is one cargo accepts. A crate whose manifest
# says `autotests = false` links one test target, `main`, and cargo refuses
# `--test fixtures` there, so the driver reads the manifest on the tree
# (#2637). A manifest that does not say so keeps the target of its own.
build_merge_repo "$covered" different
printf '[package]\nname = "headwater-lock"\nautotests = false\n' > "$merges/repo/engine/crates/lock/Cargo.toml"
out=$(attempt_merge); status=$?
judge 'the refusal for a crate with one test target names that target and the module' 1 "$status" \
    'HEADWATER_BLESS=1 cargo test -p headwater-lock --test main fixtures:: --manifest-path' "$out"
build_merge_repo "$covered" different
printf '[package]\nname = "headwater-lock"\n# autotests = false\n' > "$merges/repo/engine/crates/lock/Cargo.toml"
out=$(attempt_merge); status=$?
judge 'and for a crate whose manifest does not say so it names the file' 1 "$status" \
    'HEADWATER_BLESS=1 cargo test -p headwater-lock --test fixtures --manifest-path' "$out"

build_merge_repo "$covered" same
out=$(attempt_merge); status=$?
judge 'two sides that write the same value merge, which no attribute prevents' 0 "$status" \
    '' "$out"
value=$(head -1 "$merges/repo/engine/crates/lock/fixtures/corpus.lock")
judge 'and the merged value is the one both sides wrote, true of neither tree' 0 0 \
    '387 seen' "$value"

build_merge_repo '' different
out=$(attempt_merge); status=$?
judge 'an artifact no attribute covers still merges by the ordinary rules' 1 "$status" \
    'CONFLICT' "$out"

# And the gate reports a clone that has the attribute and not the driver.
unset_driver=$(cd "$scratch" && git config --unset merge.headwater-regenerate.driver 2>/dev/null; sh .githooks/pre-commit 2>&1)
judge 'the gate reports a clone with no merge driver configured' 0 0 \
    'this clone has no merge driver for a derived artifact' "$unset_driver"

# And a clone that sets the driver and has not selected it in
# `info/attributes`, where the committed `-merge` alone would keep every fold
# from the driver (#1058). The gate selects it.
no_override=$(cd "$scratch" && git config merge.headwater-regenerate.driver ".githooks/merge-regenerate %O %A %B %P" && rm -f "$(git rev-parse --git-path info/attributes)" && sh .githooks/pre-commit 2>&1)
judge 'the gate selects the driver in a clone that configured it' 0 0 \
    'selected the merge driver for' "$no_override"
selected=$(cd "$scratch" && cat "$(git rev-parse --git-path info/attributes)" 2>/dev/null)
judge 'and the selection names the lock, a fold the driver refuses' 0 0 \
    '.headwater/taxonomy.lock merge=headwater-regenerate' "$selected"
again=$(cd "$scratch" && sh .githooks/select-merge-driver 2>&1)
refute 'and a second run selects nothing more' 'selected the merge driver' "$again"

# The guard. Without the driver config the selector selects nothing, and it
# removes every line an earlier run wrote, because a driver line with no config
# is the text merge #1058 closed. Delete the guard and this goes red.
unguarded=$(cd "$scratch" && git config --unset merge.headwater-regenerate.driver; sh .githooks/select-merge-driver >/dev/null 2>&1; cat "$(git rev-parse --git-path info/attributes)" 2>/dev/null)
refute 'without the driver config no driver line is left in info/attributes' \
    'merge=headwater-regenerate' "$unguarded"

# A line for a path that is no longer a fold is removed, and a line the
# selector does not own is kept byte for byte.
stale=$(cd "$scratch" && git config merge.headwater-regenerate.driver ".githooks/merge-regenerate %O %A %B %P" && printf 'x.bin -diff\ndocs/decisions/README.md merge=headwater-regenerate\n' >> "$(git rev-parse --git-path info/attributes)" && sh .githooks/select-merge-driver >/dev/null 2>&1; cat "$(git rev-parse --git-path info/attributes)")
refute 'a driver line for a record-shaped path is removed' \
    'docs/decisions/README.md merge=headwater-regenerate' "$stale"
judge 'and a line the selector does not own is kept' 0 0 'x.bin -diff' "$stale"
judge 'and every fold is still selected' 0 0 '.headwater/taxonomy.lock merge=headwater-regenerate' "$stale"

# And the gate reports an absolute `core.hooksPath`, which `EnterWorktree`
# writes on every call, and says nothing about the relative one `CLAUDE.md`
# instructs. Both arms exit 0. This invocation is by a relative path from
# `$scratch` itself, so `$0` resolves inside `$scratch/.githooks` regardless
# of what the config value holds — it never actually exercises the handoff,
# only the report clause that reads the value after it. The worktree-pair
# case below is what exercises the handoff itself.
absolute_hooks=$(cd "$scratch" && git config core.hooksPath "$scratch/.githooks" && sh .githooks/pre-commit 2>&1); absolute_status=$?
judge 'the gate reports an absolute core.hooksPath and lets the commit through' 0 "$absolute_status" \
    'core.hooksPath is absolute' "$absolute_hooks"
judge 'and the report explains the handoff already ran this worktrees own body' 0 0 \
    'handed off from the checkout the value names, so' "$absolute_hooks"
relative_hooks=$(cd "$scratch" && git config core.hooksPath .githooks && sh .githooks/pre-commit 2>&1); relative_status=$?
judge 'a relative core.hooksPath lets the commit through' 0 "$relative_status" '' "$relative_hooks"
refute 'and says nothing about the hooks path' 'core.hooksPath is absolute' "$relative_hooks"

# The decisive fixture: a real worktree pair, not the single-checkout
# stand-in above. `git worktree add` gives the second checkout its own
# branch and its own copy of `.githooks/pre-commit`, distinguishable from the
# first's by one line only this case plants. `core.hooksPath` is set
# absolute to the *main* checkout (`$scratch`), and the commit that matters
# runs for real inside the *worktree*, through git's own hook resolution
# rather than a hand-typed `sh .githooks/pre-commit` — that is what makes
# this the one case that can tell which body ran. Before the handoff exists,
# this fails for exactly that reason: the marker text is absent, not a
# missing file or a missing engine, because the worktree carries no engine of
# its own and the gate exits 0 either way.
worktree=$(mktemp -d) || exit 1
git -C "$scratch" worktree add -q -b 925-worktree-fixture "$worktree" >/dev/null 2>&1 || exit 1
marker='headwater: fixture marker, this worktree ran its own pre-commit'
sed -i "1a echo '$marker'" "$worktree/.githooks/pre-commit"
git -C "$scratch" config core.hooksPath "$scratch/.githooks"
worktree_commit=$(
    cd "$worktree" || exit 1
    git add .githooks/pre-commit
    git -c user.name=fixtures -c user.email=fixtures@invalid \
        commit -qm "the worktree commits its own differing hook body" 2>&1
); worktree_status=$?
git -C "$scratch" config core.hooksPath .githooks
git -C "$scratch" worktree remove -f "$worktree" >/dev/null 2>&1
git -C "$scratch" branch -qD 925-worktree-fixture >/dev/null 2>&1
judge 'a worktree with core.hooksPath absolute to the main checkout still runs its own pre-commit body' \
    0 "$worktree_status" "$marker" "$worktree_commit"

# Either profile builds an engine this gate runs.
#
# The tree these two cases stand on is one the gate must refuse, which is what
# makes them mean anything. A clean tree cannot state this: the gate exits 0
# when it ran and found nothing, and it exits 0 when it found no engine at all,
# so a case over a clean tree passes on a gate that never ran a rule. A refusal
# can only come from an engine that ran.
reset
seed_draft
move "$draft" draft discharged
mkdir -p "$scratch/engine/target/dev-release"
mv "$scratch/engine/target/release/headwater" "$scratch/engine/target/dev-release/headwater"
out=$(gate); status=$?
judge 'a dev-release engine and no release one refuses the same movement' 1 "$status" \
    'lifecycle.transition.not_permitted (OB-LIFE-1): HW-OBL-0126 moved from `draft` to `discharged`' "$out"

# And neither profile, over that same refusable tree. The gate says so and lets
# the commit through, because a clone behind on a setup step is not a defect in
# the commit in front of it. This is the one case here that passes a tree every
# other case refuses, so it is also the control for the case above.
mv "$scratch/engine/target/dev-release/headwater" "$hold/moved-engine"
out=$(gate); status=$?
judge 'no engine of either profile passes that same tree through, and says so' 0 "$status" \
    'no built engine, so this commit is not checked for prose' "$out"
judge 'the fail-open line names the cheaper build as well as the shipped one' 0 0 \
    '--profile dev-release -p headwater-cli' "$out"
mv "$hold/moved-engine" "$scratch/engine/target/release/headwater"

# An engine older than the sources, over that same refusable tree (#2499). The
# gate counts an engine whose version is lower than `[workspace.package]
# version` in `engine/Cargo.toml` as no engine: it says so in one line that
# names both versions and lets the commit through. The two cases above are the
# control, because each is this tree with the versions equal and the gate
# refuses it. The `refute` proves the engine never ran, because a stale engine
# that ran would print the lifecycle finding it prints above.
reset
seed_draft
move "$draft" draft discharged
staged_version=$("$scratch/engine/target/release/headwater" --version 2>/dev/null | awk '{ print $NF }')
sed -i '/^\[workspace\.package\]/,/^\[/ s/^version = ".*"$/version = "999.0.0"/' "$scratch/engine/Cargo.toml"
grep -q '^version = "999.0.0"$' "$scratch/engine/Cargo.toml" || {
    printf 'FAIL setup: engine/Cargo.toml did not take the raised version\n'
    exit 1
}
out=$(gate); status=$?
judge 'an engine older than the workspace version passes the tree through, and names both versions' 0 "$status" \
    "is older than the sources, which are 999.0.0" "$out"
judge 'the stale-engine line names the version the engine reports' 0 0 \
    "headwater: engine $staged_version at $scratch/engine/target/release/headwater" "$out"
judge 'the stale-engine line names the build command' 0 0 \
    '--profile dev-release -p headwater-cli' "$out"
refute 'a stale engine never runs, so no finding of it reaches the output' \
    'lifecycle.transition.not_permitted' "$out"

# A difference in the patch field alone is a stale engine too, so the test
# reads all three fields. The raised version is derived from the staged
# engine's own, so the case needs no edit when the version moves.
reset
seed_draft
move "$draft" draft discharged
patch_version=$(printf '%s\n' "$staged_version" | awk -F. '{ printf "%s.%s.%d", $1, $2, $3 + 1 }')
sed -i "/^\[workspace\.package\]/,/^\[/ s/^version = \".*\"\$/version = \"$patch_version\"/" "$scratch/engine/Cargo.toml"
out=$(gate); status=$?
judge 'an engine one patch behind the workspace version passes the tree through, and names both versions' 0 "$status" \
    "headwater: engine $staged_version at $scratch/engine/target/release/headwater is older than the sources, which are $patch_version" "$out"
refute 'an engine one patch behind never runs' \
    'lifecycle.transition.not_permitted' "$out"

# The other two directions over the same tree. An engine above the workspace
# version runs, and refuses the movement: the test reads the order of the
# fields and not only whether they differ. A workspace version that is not
# `MAJOR.MINOR.PATCH` cannot be compared, so the engine runs as before, even
# though a reading of its leading fields would call the engine older.
reset
seed_draft
move "$draft" draft discharged
sed -i '/^\[workspace\.package\]/,/^\[/ s/^version = ".*"$/version = "0.0.1"/' "$scratch/engine/Cargo.toml"
out=$(gate); status=$?
judge 'an engine above the workspace version runs, and refuses the movement' 1 "$status" \
    'lifecycle.transition.not_permitted (OB-LIFE-1): HW-OBL-0126 moved from `draft` to `discharged`' "$out"
refute 'an engine above the workspace version prints no stale-engine line' \
    'is older than the sources' "$out"

reset
seed_draft
move "$draft" draft discharged
sed -i '/^\[workspace\.package\]/,/^\[/ s/^version = ".*"$/version = "999.0.0-dev"/' "$scratch/engine/Cargo.toml"
out=$(gate); status=$?
judge 'a workspace version that is not MAJOR.MINOR.PATCH leaves the engine to run' 1 "$status" \
    'lifecycle.transition.not_permitted (OB-LIFE-1): HW-OBL-0126 moved from `draft` to `discharged`' "$out"

# --- the push gate, and the board claim it warns about -----------------------
#
# `.githooks/pre-push` warns about an issue the push works on that nobody has
# claimed. Until #1273 it also refused a push while an unreviewed `site/*`
# resolution was pending; the pages merge as text now. The warning reaches the
# network, so every case here plants a `gh` on PATH rather than calling one. A
# case that asserted silence against a real `gh` would pass on a clone with no
# login, which is the shape of a check that cannot run reading as one that does.
#
# The third case is the one the real board found. A pull request and an issue
# share one number space and `gh issue view` answers for both, so the `(#903)` a
# squash merge appends to a subject resolves as an issue with no assignee — the
# exact shape of the thing being warned about. Every silence here is paired with
# the instrument that proves it is a true negative.

pushes=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch" "$hold" "$merges" "${worktree:-}" "$pushes" "${worktree_push:-}"' EXIT HUP INT TERM

mkdir -p "$pushes/bin" "$pushes/repo/.githooks"
cp "$root/.githooks/pre-push" "$pushes/repo/.githooks/"
chmod +x "$pushes/repo/.githooks/pre-push"

# The planted `gh`. It answers exactly what the hook's own `--jq` composes, a
# url and an assignee count, for the three numbers these cases use. Any other
# number exits non-zero, which is the fail-open path a rate limit takes.
cat > "$pushes/bin/gh" <<'STUB'
#!/bin/sh
for arg in "$@"; do
    case $arg in
        [0-9]*) number=$arg ;;
    esac
done
case ${number:-none} in
    901) echo "https://github.com/fixture/fixture/issues/901 0" ;;
    902) echo "https://github.com/fixture/fixture/issues/902 1" ;;
    903) echo "https://github.com/fixture/fixture/pull/903 0" ;;
    *) exit 1 ;;
esac
STUB
chmod +x "$pushes/bin/gh"

(
    cd "$pushes/repo" || exit 1
    git init -q -b main .
    git config user.name fixtures
    git config user.email fixtures@invalid
    echo base > a.txt
    git add -A
    git commit -qm "a subject naming nothing" --no-verify
    echo one > b.txt
    git add -A
    git commit -qm "Work the unclaimed thing (Refs #901)" --no-verify
    echo two > c.txt
    git add -A
    git commit -qm "Work the claimed thing (Refs #902)" --no-verify
    echo three > d.txt
    git add -A
    git commit -qm "Land the branch (#903)" --no-verify
) >/dev/null 2>&1

at() {
    git -C "$pushes/repo" rev-parse "$1"
}

# Feed the hook one ref line, the way git feeds it a push: the local tip and the
# tip the remote already holds.
push_from() {
    (
        cd "$pushes/repo" || exit 1
        printf 'refs/heads/main %s refs/heads/main %s\n' "$1" "$2" |
            PATH="$pushes/bin:$PATH" sh .githooks/pre-push origin dummy 2>&1
    )
}

zeroes=0000000000000000000000000000000000000000
none=$(at main~3)
unclaimed_at=$(at main~2)
claimed_at=$(at main~1)
merge_at=$(at main)

out=$(push_from "$unclaimed_at" "$none"); status=$?
judge 'a push naming an issue nobody claimed warns and lets it through' 0 "$status" \
    '#901 is unassigned' "$out"
judge 'the warning names the one command that claims it' 0 0 \
    'gh issue edit 901 --add-assignee @me' "$out"

out=$(push_from "$claimed_at" "$unclaimed_at"); status=$?
judge 'a push naming an issue that is already claimed says nothing' 0 "$status" '' "$out"
refute 'and the silence is not the warning firing on the claimed number' '#902 is unassigned' "$out"

out=$(push_from "$merge_at" "$claimed_at"); status=$?
judge 'a number that is a pull request is not an unclaimed issue' 0 "$status" '' "$out"
refute 'and the pull request number draws no warning' '#903 is unassigned' "$out"

out=$(push_from "$none" "$none"); status=$?
judge 'a range naming no number at all reaches no network and says nothing' 0 "$status" '' "$out"

out=$(push_from "$zeroes" "$merge_at"); status=$?
judge 'deleting a ref carries no commits to read' 0 "$status" '' "$out"

# The instrument for the four silences above, and it runs the same range as the
# very first case: a warning fired there, so anything that stops it firing here
# is the lookup failing rather than the hook never reaching it.
#
# First failure, and the one that actually happens: a `gh` that answers with an
# error. A secondary rate limit reports as an invalid token, so no non-zero exit
# from `gh` is ever read as an answer about who holds an issue.
cat > "$pushes/bin/gh" <<'STUB'
#!/bin/sh
echo "error: the token in the keyring is invalid" >&2
exit 1
STUB
chmod +x "$pushes/bin/gh"
out=$(push_from "$unclaimed_at" "$none"); status=$?
judge 'a gh that errors is silence rather than a verdict about the board' 0 "$status" '' "$out"
refute 'and an errored lookup warns about nothing it could not read' '#901 is unassigned' "$out"

# Second failure: no `gh` on PATH at all, which is a different branch of the
# hook. `gh` lives in the same directory as everything else the hook runs, so
# removing it means a PATH holding only the tools the hook needs — and an
# instrument that quietly held no `git` either would make this case pass by
# never starting. The two cases below are that instrument checking itself.
mkdir -p "$pushes/nogh"
for tool in git sh grep sort tr timeout cat; do
    resolved=$(command -v "$tool" 2>/dev/null)
    case $resolved in
        /*) ln -sf "$resolved" "$pushes/nogh/$tool" ;;
        *) [ -x "/usr/bin/$tool" ] && ln -sf "/usr/bin/$tool" "$pushes/nogh/$tool" ;;
    esac
done
sees_git=no
sees_gh=no
PATH="$pushes/nogh" command -v git >/dev/null 2>&1 && sees_git=yes
PATH="$pushes/nogh" command -v gh >/dev/null 2>&1 && sees_gh=yes
judge 'the PATH that removes gh still resolves git' 0 0 yes "$sees_git"
judge 'and that PATH resolves no gh' 0 0 no "$sees_gh"

out=$(
    cd "$pushes/repo" || exit 1
    printf 'refs/heads/main %s refs/heads/main %s\n' "$unclaimed_at" "$none" |
        PATH="$pushes/nogh" sh .githooks/pre-push origin dummy 2>&1
); status=$?
judge 'no gh on PATH is silence rather than a verdict about the board' 0 "$status" '' "$out"
refute 'and it does not warn about the number it could not look up' '#901 is unassigned' "$out"

# Put the answering `gh` back, so the refutation in the last case means the
# warning was preempted rather than that it had nothing to say. It also gains
# the four numbers the rebase and merge cases below name.
cat > "$pushes/bin/gh" <<'STUB'
#!/bin/sh
for arg in "$@"; do
    case $arg in
        [0-9]*) number=$arg ;;
    esac
done
case ${number:-none} in
    901) echo "https://github.com/fixture/fixture/issues/901 0" ;;
    902) echo "https://github.com/fixture/fixture/issues/902 1" ;;
    903) echo "https://github.com/fixture/fixture/pull/903 0" ;;
    904) echo "https://github.com/fixture/fixture/issues/904 0" ;;
    905) echo "https://github.com/fixture/fixture/issues/905 0" ;;
    906) echo "https://github.com/fixture/fixture/issues/906 0" ;;
    907) echo "https://github.com/fixture/fixture/issues/907 0" ;;
    *) exit 1 ;;
esac
STUB
chmod +x "$pushes/bin/gh"

# The rebase case #941 exists for: the remote tip a push carries is not always
# an ancestor of the tip landing. A branch pushed once, then rebased onto an
# upstream that moved in the meantime, reports its *pre-rebase* tip as
# `remote_sha` — git itself does this, `--force-with-lease` included — so
# `$remote_sha..$local_sha` walks both the branch's own rebased commit and
# every commit the rebase carried in underneath it.
#
# `refs/remotes/origin/*` is what a real clone would hold after the fetch a
# rebase onto `origin/main` performs, and `--not --remotes` is the range the
# hook already falls back to for a first push. Writing those refs by hand
# with `update-ref` stands in for the fetch without needing a real remote
# transport, the way `push_from` itself stands in for a real push.
(
    cd "$pushes/repo" || exit 1
    git checkout -qb 941-rebase-fixture main
    echo four > e.txt
    git add -A
    git commit -qm "Work the branch's own thing (Refs #904)" --no-verify
) >/dev/null 2>&1
pre_rebase=$(at 941-rebase-fixture)

(
    cd "$pushes/repo" || exit 1
    git checkout -q main
    echo five > f.txt
    git add -A
    git commit -qm "Land more work upstream while the branch was out (Refs #905)" --no-verify
) >/dev/null 2>&1
new_main=$(at main)

git -C "$pushes/repo" update-ref refs/remotes/origin/main "$new_main"
git -C "$pushes/repo" update-ref refs/remotes/origin/941-rebase-fixture "$pre_rebase"

(
    cd "$pushes/repo" || exit 1
    git checkout -q 941-rebase-fixture
    git rebase -q main >/dev/null 2>&1
) >/dev/null 2>&1
post_rebase=$(at 941-rebase-fixture)

out=$(
    cd "$pushes/repo" || exit 1
    printf 'refs/heads/941-rebase-fixture %s refs/heads/941-rebase-fixture %s\n' \
        "$post_rebase" "$pre_rebase" |
        PATH="$pushes/bin:$PATH" sh .githooks/pre-push origin dummy 2>&1
); status=$?
judge 'a rebase onto a moved upstream still warns about the branch''s own unclaimed number' \
    0 "$status" '#904 is unassigned' "$out"
refute 'and it does not warn about the upstream number the rebase carried in' \
    '#905 is unassigned' "$out"

git -C "$pushes/repo" checkout -q main
git -C "$pushes/repo" branch -qD 941-rebase-fixture >/dev/null 2>&1
git -C "$pushes/repo" update-ref -d refs/remotes/origin/main >/dev/null 2>&1
git -C "$pushes/repo" update-ref -d refs/remotes/origin/941-rebase-fixture >/dev/null 2>&1

# The merge case #941 also exists for: a rebase is not the only way the
# remote tip stops being this push's whole history. A local `git merge` of
# `origin/main` into the branch leaves the pre-merge tip as the merge
# commit's *first* parent, so it is still an ancestor of the new tip — the
# ancestor check an earlier fix here relied on cannot tell this apart from a
# safe fast-forward, and a two-dot `$remote_sha..$local_sha` range reads the
# merged-in commits as this push's own for the same reason it does after a
# rebase: a two-dot diff excludes only the ancestors of `$remote_sha`, not
# the commits any other remote-tracking ref already holds. This merge is not
# a push, so it needs no `--force-with-lease`.
#
# `remote_sha` has to be the branch's position *before* its own new commit,
# not after: unlike a rebase, a merge never changes the SHA of a commit
# already on the branch, so recording the remote tip after committing #906
# would make #906 itself reachable from `origin/941-merge-fixture` and the
# fixed range would rightly say nothing about it — proving only that an
# already-claimed push stays silent, not that a new one still warns. Here
# the branch is recorded as already pushed at the fork point, `#906` is
# then a genuinely unpushed local commit, and only after that does the
# branch merge in main's own new commit.
base=$(at main)

(
	cd "$pushes/repo" || exit 1
	git checkout -qb 941-merge-fixture main
	echo six > g.txt
	git add -A
	git commit -qm "Work the branch's own thing (Refs #906)" --no-verify
) >/dev/null 2>&1

(
	cd "$pushes/repo" || exit 1
	git checkout -q main
	echo seven > h.txt
	git add -A
	git commit -qm "Land more work upstream while the branch was out (Refs #907)" --no-verify
) >/dev/null 2>&1
new_main=$(at main)

git -C "$pushes/repo" update-ref refs/remotes/origin/main "$new_main"
git -C "$pushes/repo" update-ref refs/remotes/origin/941-merge-fixture "$base"

(
	cd "$pushes/repo" || exit 1
	git checkout -q 941-merge-fixture
	git merge -q main -m "Merge main into 941-merge-fixture" >/dev/null 2>&1
) >/dev/null 2>&1
post_merge=$(at 941-merge-fixture)

out=$(
	cd "$pushes/repo" || exit 1
	printf 'refs/heads/941-merge-fixture %s refs/heads/941-merge-fixture %s\n' \
		"$post_merge" "$base" |
		PATH="$pushes/bin:$PATH" sh .githooks/pre-push origin dummy 2>&1
); status=$?
judge 'a local merge of a moved upstream still warns about the branch''s own unclaimed number' \
	0 "$status" '#906 is unassigned' "$out"
refute 'and it does not warn about the upstream number the merge carried in' \
	'#907 is unassigned' "$out"

git -C "$pushes/repo" checkout -q main
git -C "$pushes/repo" branch -qD 941-merge-fixture >/dev/null 2>&1
git -C "$pushes/repo" update-ref -d refs/remotes/origin/main >/dev/null 2>&1
git -C "$pushes/repo" update-ref -d refs/remotes/origin/941-merge-fixture >/dev/null 2>&1

# The handoff's stdin claim, proven rather than asserted from the shape of
# `exec`. A second checkout of the same repository gets its own marked copy
# of `.githooks/pre-push`, and the invocation below names the *main*
# checkout's copy directly from inside that worktree — the same relationship
# an absolute `core.hooksPath` sets up for real. The unclaimed-issue warning
# only fires by reading the ref list this hook takes on stdin, so its
# appearance proves standard input reached the handed-off body and not only
# the marker line ahead of it.
worktree_push=$(mktemp -d) || exit 1
git -C "$pushes/repo" worktree add -q -b 925-worktree-push "$worktree_push" >/dev/null 2>&1 || exit 1
push_marker='headwater: fixture marker, this worktree ran its own pre-push'
sed -i "1a echo '$push_marker' >&2" "$worktree_push/.githooks/pre-push"
out=$(
    cd "$worktree_push" || exit 1
    printf 'refs/heads/925-worktree-push %s refs/heads/925-worktree-push %s\n' "$unclaimed_at" "$zeroes" |
        PATH="$pushes/bin:$PATH" sh "$pushes/repo/.githooks/pre-push" origin dummy 2>&1
); status=$?
git -C "$pushes/repo" worktree remove -f "$worktree_push" >/dev/null 2>&1
git -C "$pushes/repo" branch -qD 925-worktree-push >/dev/null 2>&1
judge 'a worktree with core.hooksPath resolving to the main checkout still runs its own pre-push body' \
    0 "$status" "$push_marker" "$out"
judge 'and standard input still reaches it, which the unclaimed-issue warning proves' 0 0 \
    '#901 is unassigned' "$out"

# --- the push gate's refusals: a format and a projection CI would reject -----
#
# The two clauses that refuse run against a real `cargo fmt` and a planted
# engine, in a repository of their own with a one-crate workspace under
# `engine/`. The planted engine answers `generate --check` from a file, so a
# case provokes the stale projection without building anything. A case that
# needs `cargo fmt` is skipped with a line when this host has none, because a
# refusal that never ran is not one that held.

gate=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch" "$hold" "$merges" "${worktree:-}" "$pushes" "${worktree_push:-}" "$gate"' EXIT HUP INT TERM

mkdir -p "$gate/repo/.githooks" "$gate/repo/engine/crates/a/src" "$gate/repo/engine/target/dev-release"
cp "$root/.githooks/pre-push" "$gate/repo/.githooks/"
chmod +x "$gate/repo/.githooks/pre-push"
printf '[workspace]\nmembers = ["crates/a"]\nresolver = "2"\n' > "$gate/repo/engine/Cargo.toml"
printf '[package]\nname = "a"\nversion = "0.0.0"\nedition = "2021"\n' > "$gate/repo/engine/crates/a/Cargo.toml"
printf 'pub fn a() -> u8 {\n    1\n}\n' > "$gate/repo/engine/crates/a/src/lib.rs"
cat > "$gate/repo/engine/target/dev-release/headwater" <<'STUB'
#!/bin/sh
if [ "$1 $2" = "generate --check" ] && [ -e STALE ]; then
    echo "derived artifact stale: planted"
    exit 1
fi
exit 0
STUB
chmod +x "$gate/repo/engine/target/dev-release/headwater"

(
    cd "$gate/repo" || exit 1
    git init -q -b main .
    git config user.name fixtures
    git config user.email fixtures@invalid
    git add -A
    git commit -qm "a formatted tree" --no-verify
) >/dev/null 2>&1

gate_head=$(git -C "$gate/repo" rev-parse HEAD)
push_gate() {
    (
        cd "$gate/repo" || exit 1
        printf 'refs/heads/main %s refs/heads/main %s\n' "$gate_pushed" "$zeroes" |
            sh .githooks/pre-push origin dummy 2>&1
    )
}

gate_pushed=$gate_head
if command -v cargo >/dev/null 2>&1 && cargo fmt --version >/dev/null 2>&1; then
    out=$(push_gate); status=$?
    judge 'a push of a formatted tree passes both clauses' 0 "$status" "" "$out"
    refute 'and it prints no refusal' 'would change this tree' "$out"

    printf 'pub fn a()->u8{1}\n' > "$gate/repo/engine/crates/a/src/lib.rs"
    out=$(push_gate); status=$?
    judge 'a push of a tree cargo fmt would change is refused' 1 "$status" \
        'cargo fmt would change this tree' "$out"
    judge 'and the refusal names the command that repairs it' 1 "$status" \
        '(cd engine && cargo fmt --all)' "$out"

    out=$(
        cd "$gate/repo" || exit 1
        printf 'refs/heads/main %s refs/heads/main %s\n' "$gate_head" "$zeroes" |
            HEADWATER_SKIP_PUSH_GATE=1 sh .githooks/pre-push origin dummy 2>&1
    ); status=$?
    judge 'HEADWATER_SKIP_PUSH_GATE releases both clauses for one push' 0 "$status" "" "$out"

    gate_pushed=$none
    out=$(push_gate); status=$?
    judge 'a push of a ref that is not HEAD is not checked against HEAD''s tree' 0 "$status" "" "$out"
    gate_pushed=$gate_head

    printf 'pub fn a() -> u8 {\n    1\n}\n' > "$gate/repo/engine/crates/a/src/lib.rs"
    touch -d '1 hour ago' "$gate/repo/engine/crates/a/src/lib.rs"
else
    printf 'skip the format cases: this host has no cargo fmt\n'
fi

touch "$gate/repo/STALE"
out=$(push_gate); status=$?
judge 'a push whose projection is stale is refused' 1 "$status" \
    'a projection of this corpus is stale' "$out"
judge 'and the refusal carries what the engine said' 1 "$status" \
    'derived artifact stale: planted' "$out"
rm -f "$gate/repo/STALE"

touch "$gate/repo/engine/crates/a/src/lib.rs"
touch -d '1 hour ago' "$gate/repo/engine/target/dev-release/headwater"
touch "$gate/repo/STALE"
out=$(push_gate); status=$?
judge 'an engine older than its source is not trusted to call a projection stale' 0 "$status" \
    'the built engine is older than its source' "$out"
rm -f "$gate/repo/STALE"

rm -f "$gate/repo/engine/target/dev-release/headwater"
out=$(push_gate); status=$?
judge 'a clone with no built engine says so and lets the push through' 0 "$status" \
    'no built engine, so this push is not checked for stale projections' "$out"

reset
printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
