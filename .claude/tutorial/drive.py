#!/usr/bin/env python3
"""Follow the tutorial, and compare every stated output with what the verb printed.

`docs/tutorials/your-first-governed-corpus.md` states, after every step, what the
reader should now see. Each of those is a claim about this engine, and a claim in
prose is a wait stated by a string literal. This script is the verb that produces
them: it reads the commands out of the document, runs them against a scratch
repository, and diffs the result against the block the document prints.

Three properties are deliberate.

**The commands come out of the rendered document rather than out of a shell
history.** Two indented code blocks separated by a blank line are one `<pre>` in
CommonMark, so a document can present two commands as one undifferentiated paste
with no visible seam. Every code block in the tutorial is fenced, for which the
source and the rendered form agree by construction, and `assert_all_fenced`
refuses an indented block so that the property stays true.

**Nothing here writes inside the checkout.** The scratch repository goes under a
temporary directory that this script removes at the end, and `HOME` is redirected
into it so that a `~` in a tutorial command cannot escape.

**One command reaches the network, and it is step 3's.** Step 3 runs
`headwater taxonomy vendor` on the `https://` location of the zip that the real
`taxonomy/headwater-standard/v<version>` release the page names carries — the taxonomy-only route
`.github/workflows/release-taxonomy.yml` cuts, and not an engine tag. The engine
under test does the fetch itself. Every
assertion before it runs first and reaches no network, so a fetch failure here is
reported as its own claim and never read as a defect earlier. Nothing after step
3 reaches the network again.

**The first block is the one command this script does not run.** It installs the
engine from a release download, which is not a claim about the engine's output. The
runner supplies a binary on `PATH` instead, and the tutorial's own check for
that block is the one assertion kept. In release mode (`HEADWATER_TUTORIAL_RELEASE=1`,
which CI sets) `fixtures.sh` supplies the binary from the archive that block
downloads, and the version it prints must be the version the page installs
(#1985).

Run it through `.claude/tutorial/fixtures.sh`, which locates the binary.
"""

import datetime
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'tools', 'repo'))
import resolve_engine  # noqa: E402 — path must be set first

DOC = 'docs/tutorials/your-first-governed-corpus.md'
STATED_DATE = '2026-09-09'

# The paragraph after step 7 that states the size of the jump in prose (#1757),
# and the two coverage blocks whose counts it repeats: step 5's and step 7's.
JUMP_PARAGRAPH = 'The corpus did not grow.'
JUMP_FROM_BLOCK, JUMP_TO_BLOCK = 14, 21
BLOCK_COUNT = re.compile(r'(\d+) check instances')
_UNITS = ('zero one two three four five six seven eight nine ten eleven twelve thirteen '
          'fourteen fifteen sixteen seventeen eighteen nineteen').split()
_TENS = 'twenty thirty forty fifty sixty seventy eighty ninety'.split()

# The indices, in document order, of every fenced block that is a command
# rather than output. This mirrors every `run(blocks[N])` call `main()`
# below makes, plus block 0 (the release download), the one command this script
# is told never to execute. The tutorial states its own convention in
# *Before you start*: "A block is a command or it is output, and the two
# look the same" — nothing but this order-based knowledge tells the two
# apart, which is why `adopter_interface.py` imports this constant rather
# than re-deriving it by reading the page a second, different way.
COMMAND_BLOCK_INDICES = frozenset({
    0, 1, 3, 5, 10, 12, 16, 19, 22, 24, 27, 31, 34, 36, 38, 40, 41,
})

# A fence opens or closes on three or more backticks or tildes, and
# CommonMark allows an info string after the opening one (` ```sh `,
# ` ```console `) with no such allowance on the close. Matching only a bare
# ` ``` ` misses every fenced block an author opens with a language tag,
# and worse than missing that one block: the block's own closing fence,
# still bare, then flips `inside` a second time with nothing to balance it,
# so every block after it in the document is read with commands and output
# swapped. `adopter_interface.py` shares this constant rather than
# reimplementing the match, so the two documents' parsing cannot drift
# apart on this rule the way this file's own bare-backtick check once did.
FENCE_MARKER = re.compile(r'^(`{3,}|~{3,})')

failures = []
checks = 0


def today_reading(clock=time.time):
    """The date this run substitutes, on the same clock the engine stamps.

    `headwater_check::Context::from_system_clock`
    (`engine/crates/check/src/context.rs:93`) reads
    `SystemTime::now().duration_since(UNIX_EPOCH).as_secs() / 86_400` — the
    whole day count since the Unix epoch, in UTC, with no zone applied at
    all. `datetime.date.today()` reads the process's *local* calendar
    instead, which names a different day than the engine's for part of every
    day in any zone ahead of UTC. So this function mirrors the engine's arithmetic on the
    epoch second count rather than reading a local clock of any kind, and the
    two can no longer disagree.

    `clock` defaults to the real one and takes an injected one only so that
    `clock_reads_the_engine_s_day_and_not_the_local_one`, below, can hold
    this exact function to a fixed instant rather than wait for the real
    clock to reach an hour where a regression would show.
    """
    days = int(clock()) // 86_400
    return (datetime.date(1970, 1, 1) + datetime.timedelta(days=days)).isoformat()


def clock_reads_the_engine_s_day_and_not_the_local_one():
    """The regression case for #302, held by behavior rather than by having
    been fixed once: reverting `today_reading` to read `datetime.date.today()`
    makes this fail, deterministically, on whatever day it happens to run.

    `2026-01-01T12:00:00Z` is a fixed instant that falls on 2026-01-01 in UTC
    and on 2026-01-02 under `Pacific/Kiritimati` (UTC+14, the zone furthest
    ahead of UTC there is, and fixed year-round — no DST to add a second
    variable). The two readings provably differ under it, on any day this
    check itself runs.
    """
    instant = datetime.datetime(2026, 1, 1, 12, 0, 0, tzinfo=datetime.timezone.utc).timestamp()
    expect_utc = '2026-01-01'
    previous = os.environ.get('TZ')
    os.environ['TZ'] = 'Pacific/Kiritimati'
    time.tzset()
    try:
        local_reading = datetime.date.fromtimestamp(instant).isoformat()
        got = today_reading(clock=lambda: instant)
    finally:
        if previous is None:
            os.environ.pop('TZ', None)
        else:
            os.environ['TZ'] = previous
        time.tzset()
    assert local_reading != expect_utc, (
        'the fixed instant no longer diverges under Pacific/Kiritimati, so this '
        'proves nothing; pick another instant')
    detail = (f'today_reading said {got!r}; the engine (UTC) says {expect_utc!r}; '
              f'a local read under Pacific/Kiritimati said {local_reading!r}')
    return got == expect_utc, detail


def read_today_under_a_hostile_zone():
    """Call the real production expression once, with the process's zone
    forced to one deliberately ahead of UTC for the read.

    `clock_reads_the_engine_s_day_and_not_the_local_one`, above, holds
    `today_reading` itself to a fixed instant, and never touches the
    statement that calls it. That leaves one gap open: a future edit that
    reverts the call site back to a local-clock read
    (`datetime.date.today().isoformat()`, as it read before #302) rather
    than editing `today_reading`, would pass that fixture unchanged, since
    the fixture never runs the call site at all. On a UTC CI runner such a
    revert is invisible on top of that, because the runner's own zone never
    diverges from UTC by itself — which is exactly why #302 went unnoticed
    by CI in the first place. Forcing a hostile zone around this read, here,
    makes that revert diverge from UTC regardless of the machine's real
    zone, CI included.

    Returns `(today, expect_utc)` for the caller to assert on. Built from
    the real clock rather than a fixed instant, on purpose: it means to run
    the literal call site as production runs it, not a stand-in for it. The
    trade-off is a race, on the order of microseconds, if the read crosses a
    UTC day boundary between the two calls below — not eliminated, but far
    too small to be a source of a flaky run in practice.
    """
    previous = os.environ.get('TZ')
    os.environ['TZ'] = 'Pacific/Kiritimati'
    time.tzset()
    try:
        today = today_reading()
    finally:
        if previous is None:
            os.environ.pop('TZ', None)
        else:
            os.environ['TZ'] = previous
        time.tzset()
    expect_utc = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    return today, expect_utc


def read_body(root):
    """The tutorial's text with its front matter stripped.

    The front matter ends at the first `---` after the opening one. A split on
    the delimiter would cut at the scaffolded front matter that step 6 prints
    inside a fence, which is a `---` the document quotes rather than one it uses.
    """
    lines = open(os.path.join(root, DOC)).read().split('\n')
    if lines and lines[0] == '---':
        lines = lines[lines.index('---', 1) + 1:]
    return '\n'.join(lines)


def number_word(n):
    """`n` as an English number word, for 0 to 99, as the tutorial writes one."""
    if n < 20:
        return _UNITS[n]
    tens, units = divmod(n, 10)
    return _TENS[tens - 2] + ('-' + _UNITS[units] if units else '')


def prose_counts_match_blocks(text, blocks):
    """The paragraph after step 7 that opens `The corpus did not grow.` repeats
    numbers that two output blocks show, and nothing else read it (#1757): it
    was moved by hand from 7 to 21 to 8 to 22, then to 8 to 23 when #1832 added
    a rule.

    The paragraph must state the jump as `from <a> to <b>`, where `a` is the
    count in step 5's coverage block and `b` the count in step 7's, and it must
    state the size of the jump, `b - a`, as a number word or in digits. Every
    other number it states, in either form, is a claim no block holds, so it
    fails too. The paragraph is found outside fences only, and exactly once.
    Returns `(ok, detail)`.
    """
    outside, inside = [], False
    for line in text.split('\n'):
        if FENCE_MARKER.match(line.strip()):
            inside = not inside
        elif not inside:
            outside.append(line)
    found = [line for line in outside if line.startswith(JUMP_PARAGRAPH)]
    if len(found) != 1:
        return False, f'expected one paragraph opening {JUMP_PARAGRAPH!r} and found {len(found)}'
    paragraph = found[0]
    counts = []
    for index in (JUMP_FROM_BLOCK, JUMP_TO_BLOCK):
        match = BLOCK_COUNT.search(blocks[index]) if index < len(blocks) else None
        if not match:
            return False, f'block {index} states no "<n> check instances" count'
        counts.append(int(match.group(1)))
    a, b = counts
    size = b - a
    if not 0 <= size < 100:
        return False, f'the blocks state {a} and {b}, a jump this check cannot name'
    if f'from {a} to {b}' not in paragraph:
        return False, f'the blocks state {a} then {b}, and the paragraph does not say "from {a} to {b}"'
    words = {number_word(n): n for n in range(100)}
    stated = [int(token) if token.isdigit() else words[token]
              for token in re.findall(r'\d+|[a-z]+(?:-[a-z]+)?', paragraph.lower())
              if token.isdigit() or token in words]
    # The `from a to b` phrase accounts for one `a` and one `b`; the size must be
    # stated once more than that, which still holds when it equals `a` or `b`.
    if stated.count(size) <= [a, b].count(size):
        return False, (f'the blocks state a jump of {size} ({number_word(size)}), '
                       f'and the paragraph does not state it')
    unheld = [n for n in stated if n not in (a, b, size)]
    if unheld:
        return False, f'the paragraph states {unheld}, which no block holds; it may state only {a}, {b} and {size}'
    return True, f'the paragraph states from {a} to {b} and a jump of {size}, as blocks {JUMP_FROM_BLOCK} and {JUMP_TO_BLOCK} show'


def stale_prose_counts_are_refused(text, blocks):
    """The regression case for #1757: the jump paragraph after step 7, fed in
    the stale forms it has actually had, must fail the prose claim.

    #1832 moved the step 9 block from 22 to 23 check instances and the
    paragraph was moved by hand; before that it was moved by hand from 7 to 21
    to 8 to 22. Each case below is a copy of the real document with only the
    paragraph changed, so a case passes only if the check reads the paragraph.

    The cases start from a paragraph written from the blocks, which is true by
    construction, and not from the page's own paragraph. So this self-test
    fails only when the check is broken, and a stale page fails the claim
    above and not this one. Returns `(ok, detail)`, where `ok` means the true
    paragraph passed and every stale case was refused.
    """
    matches = [BLOCK_COUNT.search(blocks[i]) if i < len(blocks) else None
               for i in (JUMP_FROM_BLOCK, JUMP_TO_BLOCK)]
    if not all(matches):
        return False, 'the self-test needs a "<n> check instances" count in both blocks'
    a, b = (int(m.group(1)) for m in matches)
    word = number_word(b - a)
    current = (f'{JUMP_PARAGRAPH} The count of checks that ran went from {a} to {b}, because '
               f'a typed document is a document that rules can reach. Type a document, and '
               f'{word} more questions become answerable about it.')
    text = '\n'.join([line for line in text.split('\n') if not line.startswith(JUMP_PARAGRAPH)]
                     + ['', current])
    ok, detail = prose_counts_match_blocks(text, blocks)
    if not ok:
        return False, f'the prose claim refused a paragraph written from the blocks: {detail}'
    # The paragraph is the one line that opens with the phrase; a line that
    # quotes the phrase after other text is not a second jump paragraph.
    quoted = text + f'\n\n- A reader may quote "{JUMP_PARAGRAPH}" in another paragraph.'
    ok, detail = prose_counts_match_blocks(quoted, blocks)
    if not ok:
        return False, f'the prose claim counted a line that quotes the opening mid-line: {detail}'
    stale = {
        'the paragraph before #1832 (the jump ends one short, and the word follows it)':
            current.replace(f'from {a} to {b}', f'from {a} to {b - 1}')
                   .replace(f' {word} ', f' {number_word(b - 1 - a)} '),
        'the jump is right and the word for its size is not':
            current.replace(f' {word} ', f' {number_word(b - a - 1)} '),
        'the jump starts from a count no block shows':
            current.replace(f'from {a} to', f'from {a - 1} to'),
        'the jump is stated backward':
            current.replace(f'from {a} to {b}', f'from {b} to {a}'),
        'the size of the jump is not stated':
            current.replace(f' {word} ', ' '),
        'a fourth number that no block shows':
            current + ' It took 2 commands.',
    }
    spelled = {0: 'zero', 15: 'fifteen', 20: 'twenty', 23: 'twenty-three', 99: 'ninety-nine'}
    wrong = [n for n, w in spelled.items() if number_word(n) != w]
    if wrong:
        return False, f'number_word spells {wrong} wrong'
    survivors = []
    for case, paragraph in stale.items():
        if paragraph == current:
            return False, f'the self-test case did not change the paragraph: {case}'
        ok, _ = prose_counts_match_blocks(text.replace(current, paragraph), blocks)
        if ok:
            survivors.append(case)
    for case, edited in {
        'no jump paragraph': text.replace(current, current[len(JUMP_PARAGRAPH):].lstrip()),
        'two jump paragraphs': text.replace(current, current + '\n\n' + current),
        'the only jump paragraph is quoted inside a fence':
            text.replace(current, '```\n' + current + '\n```'),
    }.items():
        ok, _ = prose_counts_match_blocks(edited, blocks)
        if ok:
            survivors.append(case)
    return not survivors, 'the prose claim passed a stale paragraph: ' + '; '.join(survivors)


# A calendar date anywhere in a line, with no digit on either side, so the
# date inside a timestamp such as `2026-09-09T10:00` is read too.
ISO_DATE = re.compile(r'(?<!\d)\d{4}-\d{2}-\d{2}(?!\d)')


def block_dates_are_the_stated_date(blocks):
    """Every calendar date inside a fenced block of the tutorial is STATED_DATE.

    `normalize` replaces the date of the walk with STATED_DATE in the run's
    output and in the stated block alike. So a block that holds the date of the
    walk in place of STATED_DATE passes on the day of the walk and fails on
    every later day (#2431): #2428 moved `last_verified` inside the step 6
    sample to the release date, and #2486 had to put it back. The rule is
    static and reads no clock, so it fails on the day the date is written.
    The front matter of the tutorial is not a block, and its own
    `last_verified` is free to move. Returns `(ok, detail)`; a page whose
    blocks hold no date at all fails, because the rule then measured nothing.
    """
    stated, other = 0, []
    for index, block in enumerate(blocks):
        for date in ISO_DATE.findall(block):
            if date == STATED_DATE:
                stated += 1
            else:
                other.append(f'block {index + 1} states {date}')
    if other:
        return False, (f'every date inside a block is {STATED_DATE}, the date the walk '
                       'normalizes its run to: ' + '; '.join(other))
    if not stated:
        return False, f'no block states {STATED_DATE}, so the date rule read nothing'
    return True, f'{stated} dates, all {STATED_DATE}'


def stale_block_dates_are_refused(blocks):
    """The date rule refuses the shapes #2428 wrote: the date of a release in
    the step 6 sample, in each block that holds a date, and inside a timestamp.
    Returns `(ok, detail)`."""
    dated = [i for i, b in enumerate(blocks) if STATED_DATE in b]
    if not dated:
        return False, f'no block states {STATED_DATE} to provoke the date rule with'
    survivors = []
    for index in dated:
        for case, stale in {
                'the date of a release': '2026-12-16',
                'a timestamp on another day': '2026-12-16T10:00:00Z',
        }.items():
            edited = list(blocks)
            edited[index] = edited[index].replace(STATED_DATE, stale, 1)
            if block_dates_are_the_stated_date(edited)[0]:
                survivors.append(f'block {index + 1}: {case}')
    if block_dates_are_the_stated_date([b.replace(STATED_DATE, 'DATE') for b in blocks])[0]:
        survivors.append('blocks that hold no date')
    return not survivors, 'the date rule passed: ' + '; '.join(survivors)


INSTALLS_VERSION = re.compile(r'This installs version (\d+\.\d+\.\d+)\b')


def version_matches_page(text, printed):
    """In release mode, the engine under test must be the release the page
    installs (#1985): `headwater --version` must print exactly the version that
    the page's one "This installs version X" line names, outside any fence.

    Before #1985 the page was held to whatever engine the runner built, and the
    claim here was only that `--version` prints a number. So the page could
    match the default branch and not the release its first block downloads.
    Returns `(ok, detail)`.
    """
    outside, inside = [], False
    for line in text.split('\n'):
        if FENCE_MARKER.match(line.strip()):
            inside = not inside
        elif not inside:
            outside.append(line)
    found = [m.group(1) for line in outside for m in INSTALLS_VERSION.finditer(line)]
    if len(found) != 1:
        return False, f'expected one "This installs version X" line and found {len(found)}'
    printed = printed.strip()
    if printed != found[0]:
        return False, (f'the page installs version {found[0]} and the engine under test '
                       f'prints {printed!r}; release mode drives the release the page installs')
    return True, f'the engine under test prints {printed}, the version the page installs'


def version_claim_refuses_another_engine(text):
    """The self-test for `version_matches_page`, in three directions: the
    version the page names passes, and another version, a version with a
    suffix, empty output, a page with no "This installs version" line and a
    page with two each fail. The cases start from the page's own line, so this
    fails only when the check is broken. Returns `(ok, detail)`.
    """
    match = INSTALLS_VERSION.search(text)
    if not match:
        return False, 'the self-test needs a "This installs version X" line on the page'
    named = match.group(1)
    ok, detail = version_matches_page(text, named + '\n')
    if not ok:
        return False, f'the version claim refused the version the page names: {detail}'
    major, minor, patch = (int(n) for n in named.split('.'))
    line = match.group(0)
    survivors = []
    for case, (page, printed) in {
        'a later release': (text, f'{major}.{minor}.{patch + 1}'),
        'an earlier minor release': (text, f'{major}.{max(minor - 1, 0)}.{patch}' if minor else f'{major + 1}.0.0'),
        'the named version with a suffix': (text, named + '-dev'),
        'no output': (text, ''),
        'no "This installs version" line': (text.replace(line, 'This installs the engine'), named),
        'two "This installs version" lines': (text + '\n\n' + line + ' again.', named),
        'the only line is quoted inside a fence': (text.replace(line, '```\n' + line + '\n```'), named),
    }.items():
        if version_matches_page(page, printed)[0]:
            survivors.append(case)
    return not survivors, 'the version claim passed: ' + '; '.join(survivors)


def setup_runs_without_a_failure(blocks, history):
    """#2391: the setup a reader runs before the first `headwater check` has no
    step that fails on purpose. Every command that the walk ran out of a
    command block before that `headwater check` must have exited 0.

    The boundary is the first block whose text opens `headwater check`, read
    from the page and not from a block index, so an edit that puts a failing
    step back in front of it fails here. `history` is the `(block index,
    command, exit status)` of every command the walk ran, in order, with
    `None` for a command that no block of the page holds. The setup must have
    run at least one command, so a walk that ran none cannot pass in silence.
    Returns `(ok, detail)`.
    """
    boundary = next((i for i, block in enumerate(blocks)
                     if block.lstrip('\n').startswith('headwater check')), None)
    if boundary is None:
        return False, 'the page runs no `headwater check`, so the setup has no end'
    setup = [(index, command, status) for index, command, status in history
             if index is not None and index < boundary]
    if not setup:
        return False, f'the walk ran no command of a block before block {boundary}'
    failed = [f'block {index}: `{command.strip()}` exited {status}'
              for index, command, status in setup if status != 0]
    if failed:
        return False, '; '.join(failed)
    blocks_run = sorted({index for index, _, _ in setup})
    return True, f'{len(setup)} commands of blocks {blocks_run}, before block {boundary}, exited 0'


def setup_claim_refuses_a_failing_step():
    """The self-test for `setup_runs_without_a_failure`, in three directions:
    a setup whose commands all exit 0 passes, and a setup with one command that
    exits 1, a walk that ran no setup command, and a page with no `headwater
    check` each fail. A failing command after the boundary, or one that no
    block holds, does not count. Returns `(ok, detail)`.
    """
    blocks = ['curl x', 'headwater init', 'out', 'headwater taxonomy resolve',
              'headwater check', 'headwater check --strict']
    passing = [(1, 'headwater init', 0), (None, 'ls .headwater', 2),
               (3, 'headwater taxonomy resolve', 0),
               (4, 'headwater check', 1), (5, 'headwater check --strict', 1)]
    if not setup_runs_without_a_failure(blocks, passing)[0]:
        return False, 'the setup claim refused a setup whose commands all exit 0'
    survivors = [case for case, (page, history) in {
        'a setup command that exits 1': (
            blocks, [(1, 'headwater init', 0), (3, 'headwater taxonomy resolve', 1)]),
        'a walk that ran no setup command': (blocks, [(4, 'headwater check', 0)]),
        'a page with no headwater check': (
            [b.replace('headwater check', 'headwater infer') for b in blocks], passing),
    }.items() if setup_runs_without_a_failure(page, history)[0]]
    return not survivors, 'the setup claim passed: ' + '; '.join(survivors)


def read_blocks(root):
    """Every fenced code block of the tutorial body, and whether it is marked trimmed.

    The tutorial states its own convention in *Before you start*: "A block that
    is shorter than the real output says so on the line above it." A block is
    marked when the nearest prose paragraph above it opens with `Trimmed`, and
    one marker covers the run of fences under it, which is how steps 5, 7, 9
    and 10 show two or three cuts of one run.

    The flag is what `compare` holds the page to. A comparison that passes on a
    subset of the real output is a claim that the block is a cut of it, and a cut
    the page does not declare is the page breaking its own rule. That is the one
    thing fourteen steps of substring matching cannot otherwise see.
    """
    lines = read_body(root).split('\n')
    blocks, trimmed, current, inside, paragraph = [], [], [], False, ''
    for line in lines:
        if FENCE_MARKER.match(line.strip()):
            if inside:
                blocks.append('\n'.join(current))
                trimmed.append(paragraph.lstrip('*').lower().startswith('trimmed'))
                current = []
            inside = not inside
            continue
        if inside:
            current.append(line)
            continue
        if line.startswith('    ') and line.strip():
            raise SystemExit(
                'tutorial: an indented code block is outside a fence, and CommonMark '
                'joins two of those into one <pre>: ' + line[:60])
        if line.strip():
            paragraph = line.strip()
    if inside:
        raise SystemExit('tutorial: an unclosed code fence')
    return blocks, trimmed


def normalize(text, today):
    return [line.rstrip() for line in text.replace(today, STATED_DATE).strip('\n').split('\n')]


def compare(label, actual, stated, today, subset=False, index=None, trimmed=None):
    global checks
    checks += 1
    got, want = normalize(actual, today), normalize(stated, today)
    ok = all(line in got for line in want) if subset else got == want
    print(('ok   ' if ok else 'FAIL ') + label)
    if not ok:
        failures.append(label)
        print('  the tutorial states:')
        for line in want:
            print('    | ' + line)
        print('  the run printed:')
        for line in got[:40]:
            print('    | ' + line)
    # A subset match means the block is a cut of the real output, so the page owes
    # the reader the marker its own convention promises.
    if subset and index is not None and trimmed is not None:
        assert_true(f'{label}: the page declares this block trimmed', trimmed[index],
                    'the block matches part of the output and no `Trimmed` line stands above it')


def assert_true(label, condition, detail=''):
    global checks
    checks += 1
    print(('ok   ' if condition else 'FAIL ') + label)
    if not condition:
        failures.append(label)
        if detail:
            print('  ' + detail)


def main():
    root = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.getcwd()
    binary = os.environ.get('HEADWATER_BIN') or resolve_engine.resolve_engine_bin(root)
    if not binary or not os.access(binary, os.X_OK):
        raise SystemExit('tutorial: ' + resolve_engine.missing_message(root))

    blocks, trimmed = read_blocks(root)
    if len(blocks) != 42:
        raise SystemExit(f'tutorial: expected 42 code blocks and found {len(blocks)}')

    # #1757: the paragraph after step 7 repeats the two coverage counts and their
    # difference in prose; this holds the prose to the blocks, which `compare`
    # holds to the engine.
    body = read_body(root)
    ok, detail = prose_counts_match_blocks(body, blocks)
    assert_true('step 7: the jump paragraph states the counts its blocks show', ok, detail)
    ok, detail = stale_prose_counts_are_refused(body, blocks)
    assert_true('step 7: the jump paragraph claim refuses a stale paragraph', ok, detail)
    ok, detail = version_claim_refuses_another_engine(body)
    assert_true('before you start: the release-mode version claim refuses another engine', ok, detail)
    # #2431: a date inside a block is the stated date, never the date of a walk.
    ok, detail = block_dates_are_the_stated_date(blocks)
    assert_true(f'every date inside a block is {STATED_DATE}', ok, detail)
    ok, detail = stale_block_dates_are_refused(blocks)
    assert_true('the block date rule refuses the date of a release', ok, detail)

    ok, detail = setup_claim_refuses_a_failing_step()
    assert_true('setup: the claim that no setup step fails refuses a failing one', ok, detail)

    ok, detail = clock_reads_the_engine_s_day_and_not_the_local_one()
    assert_true("the substitution clock reads the engine's UTC day, not the local one", ok, detail)

    # #302: today's date must come from today_reading(), never
    # datetime.date.today() directly — see that function's docstring for why.
    today, expect_utc = read_today_under_a_hostile_zone()
    assert_true("the call site reads the engine's UTC day under a hostile local zone",
                today == expect_utc,
                f'the call site read {today!r} with the zone forced to Pacific/Kiritimati; '
                f'the UTC date at the same moment is {expect_utc!r}')
    scratch = tempfile.mkdtemp(prefix='headwater-tutorial-')
    env = dict(os.environ)
    env['PATH'] = os.path.dirname(binary) + os.pathsep + env['PATH']
    env['HOME'] = scratch
    # No system git config either: `headwater new` writes `drafted_by` from
    # `git config user.name` (#2153), and a runner whose `/etc/gitconfig`
    # names a person would add a line that the page does not print. The
    # identity of a commit comes from the four variables below.
    env['GIT_CONFIG_NOSYSTEM'] = '1'
    env.pop('GIT_CONFIG_GLOBAL', None)
    env['GIT_AUTHOR_NAME'] = env['GIT_COMMITTER_NAME'] = 'You'
    env['GIT_AUTHOR_EMAIL'] = env['GIT_COMMITTER_EMAIL'] = 'you@example.com'
    cwd = {'at': scratch}

    # Every command this walk ran, with the block it came from and its exit
    # status, in order, so that `setup_runs_without_a_failure` can hold the
    # setup to exit 0 (#2391). A command belongs to the last block `used`
    # returned when that block holds it, whole or as one of its lines. Three
    # blocks can hold the same text, so the text alone does not name a block.
    history = []
    last = {'index': None}

    def run(command):
        result = subprocess.run(['bash', '-c', command], cwd=cwd['at'], env=env,
                                capture_output=True, text=True)
        index = last['index']
        if index is None or command.strip() not in (
                [blocks[index].strip()] + [line.strip() for line in blocks[index].split('\n')]):
            index = None
        history.append((index, command, result.returncode))
        return result

    # Every block index a command actually came from, so this run can hold
    # `COMMAND_BLOCK_INDICES` to what it did rather than to what a comment
    # claims it did. `adopter_interface.py` reads that constant as the
    # tutorial's command/output boundary, and nothing before this checked
    # that the constant and this function still agreed.
    executed = set()

    def used(index):
        executed.add(index)
        last['index'] = index
        return blocks[index]

    try:
        # Before you start. The release download is the one block not run.
        # In release mode `fixtures.sh` ran it in effect, and the engine must
        # be the release the page installs (#1985).
        printed = run('headwater --version').stdout
        assert_true('before you start: headwater --version prints a number',
                    re.match(r'^\d+\.\d+\.\d+', printed.strip()) is not None)
        if os.environ.get('HEADWATER_TUTORIAL_RELEASE') == '1':
            ok, detail = version_matches_page(body, printed)
            assert_true('before you start: the engine is the release the page installs', ok, detail)
            if not ok:
                # A walk against another engine tests nothing the page
                # claims, and `fixtures.sh` holds this stop with a binary
                # that prints another version.
                raise SystemExit('tutorial: release mode stops before step 1, because the engine '
                                 'under test is not the release the page installs')

        def cut(label, actual, index):
            """A block the page presents as a cut of the real output."""
            compare(label, actual, blocks[index], today, subset=True,
                    index=index, trimmed=trimmed)

        def whole(label, actual, index):
            """A block the page presents as the whole of what a command printed."""
            compare(label, actual, blocks[index], today)

        # Step 1.
        first = used(1).strip('\n').split('\n')
        run(first[0])
        cwd['at'] = os.path.join(scratch, 'headwater-tutorial')
        for command in first[2:]:
            run(command)
        whole('step 1: ls docs/decisions', run('ls docs/decisions').stdout, 2)

        # Step 2.
        whole('step 2: headwater init', run(used(3).strip()).stdout, 4)
        compare('step 2: ls .headwater', run('ls .headwater').stdout,
                'overlay.yml\ntaxonomy.yml', today)

        # Step 3. The one command in this suite that reaches the network:
        # `headwater taxonomy vendor` fetches the zip of the real
        # `taxonomy/headwater-standard/v<version>` release the page names
        # itself. A fetch or
        # network failure here is reported as its own claim, never read as a
        # defect in a step above it, and nothing below this step reaches the
        # network again.
        result = run(used(5).strip())
        cut('step 3: the account of what vendor fetched', result.stdout + result.stderr, 6)
        whole('step 3: ls .headwater/packages/headwater-standard',
              run('ls .headwater/packages/headwater-standard').stdout, 7)

        # Step 4. The reader answers the version and the namespace by hand
        # and then resolves once, and no command of the step fails (#2391).
        #
        # One `match` arm of `headwater init` emits two messages under the same
        # condition: the report line that step 2 above compares whole, and the
        # comment it writes above `version: 0.0.0`. #276 found them drifted apart
        # — the printed one naming two routes and the written one naming a route
        # an adopter cannot take — because the printed one is held here and the
        # written one was held by nothing. The page now says what the comment
        # says, so these hold the half that had no reader. Their proper home is
        # `engine/crates/cli/tests/init.rs`, which holds both written files byte
        # for byte; these stay because they read the tutorial's own scratch tree
        # and because a drift between the page and the file is what #276 was.
        declaration = open(os.path.join(cwd['at'], '.headwater/taxonomy.yml')).read()
        for claim, token in [
                ('the copy route', 'directory copied into `.headwater/packages/` by hand'),
                ('the vendor route', '`headwater taxonomy vendor <dir-or-location> --expect <digest>`'),
                ('where the version comes from',
                 'the version that package declares'),
                ('the field the vendor route needs first, which step 3 filled', '  digest: sha256:')]:
            assert_true('step 4: what init wrote names ' + claim, token in declaration)

        # The tutorial names the line to change rather than a command, so this
        # makes the edit the reader would make by hand. The digest line is the
        # one `vendor --expect` wrote at step 3 (#1063).
        #
        # The new lines are read out of block 8, which is the output the page
        # says `grep -E 'digest:|version:' .headwater/taxonomy.yml` prints after
        # the edit, and never typed here. A literal in this file would be a
        # second copy of the package version and the release digest, and #427
        # bumped the package to 4.0.0 and moved six mentions in the tutorial
        # while this one stayed at 3.5.0, so every step from 5 to 16 failed on a
        # tutorial that was right.
        #
        # The page says to change the version only where it still says
        # `0.0.0`. An engine that already wrote the version at `vendor` leaves
        # no placeholder, and then the file must already hold the line that
        # block 8 states, so the same walk holds the page on either engine.
        path = os.path.join(cwd['at'], '.headwater/taxonomy.yml')
        source = open(path).read()
        lines = blocks[8].strip('\n').split('\n')
        assert_true('step 4: the page states the digest and the version to pin',
                    len(lines) == 2
                    and lines[0].startswith('  digest: sha256:')
                    and lines[1].startswith('  version: ') and lines[1] != '  version: 0.0.0',
                    blocks[8])
        if '  version: 0.0.0' in source:
            assert_true('step 4: step 3 wrote the digest the page states',
                        lines[0] + '\n  version: 0.0.0' in source, source)
            source = source.replace('  version: 0.0.0', lines[1])
            open(path, 'w').write(source)
        else:
            assert_true('step 4: with no placeholder, the file already pins what the page states',
                        lines[0] + '\n' + lines[1] in source, source)
        whole("step 4: grep -E 'digest:|version:'",
              run("grep -E 'digest:|version:' .headwater/taxonomy.yml").stdout, 8)

        # The namespace line is the second line of block 9, which is what the
        # page says stands under `corpus:`, and never typed here.
        source = open(path).read()
        pair = blocks[9].strip('\n').split('\n')
        assert_true('step 4: the page adds one line below `corpus:`',
                    len(pair) == 2 and pair[0] == 'corpus:' and pair[1].startswith('  namespace: '),
                    blocks[9])
        assert_true('step 4: the declaration holds one `corpus:` line',
                    source.count('\ncorpus:\n') == 1, source)
        open(path, 'w').write(source.replace('\ncorpus:\n', '\n' + '\n'.join(pair) + '\n'))
        whole("step 4: grep -A1 '^corpus:'",
              run("grep -A1 '^corpus:' .headwater/taxonomy.yml").stdout, 9)
        result = run(used(10).strip())
        whole('step 4: the lock is written', result.stdout + result.stderr, 11)
        compare('step 4: ls .headwater/taxonomy.lock',
                run('ls .headwater/taxonomy.lock').stdout, '.headwater/taxonomy.lock', today)

        # #2391: no step before the first `headwater check` fails on purpose.
        # This runs here, before step 5 runs that check, so a later step that
        # stops the walk cannot hide a failure of the setup.
        ok, detail = setup_runs_without_a_failure(blocks, history)
        assert_true('setup: every command before the first headwater check exits 0', ok, detail)

        # Step 5.
        result = run(used(12).strip())
        cut('step 5: the census', result.stdout, 13)
        cut('step 5: the coverage line', result.stdout, 14)
        cut('step 5: the findings line', result.stdout, 15)
        compare('step 5: strict exit',
                run('headwater check --strict > /dev/null 2>&1; echo $?').stdout, '0', today)

        # #1983: the page says nothing read the note's links, because nobody
        # has typed it. A broken link appended to the note gets no finding on
        # the released engine and on this one, so the claim holds on both.
        path = os.path.join(cwd['at'], 'docs/decisions/postgres-note.md')
        note = open(path).read()
        open(path, 'w').write(note + '\nSee [the old note](./gone.md).\n')
        printed = run('headwater check').stdout
        assert_true('step 5: a broken link in the untyped note gets no finding',
                    re.search(r'^\s*0 findings$', printed, re.M) is not None, printed)
        assert_true('step 5: and the coverage line still reads nothing',
                    re.search(r'^\s*1 seen, 0 classified, 0 checked,', printed, re.M) is not None,
                    printed)
        open(path, 'w').write(note)

        # #1983 (HW-DR-0177): an untyped file with foreign front matter has no
        # link read either. The released engine still reads it and reports the
        # link, so this half runs only on the engine of this tree. The guard
        # goes when the page installs a release that carries #1983.
        if os.environ.get('HEADWATER_TUTORIAL_RELEASE') != '1':
            path = os.path.join(cwd['at'], 'docs/loose/foreign.md')
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, 'w').write('---\nlayout: home\n---\n\n# Foreign\n\nSee [the old note](./gone.md).\n')
            printed = run('headwater check').stdout
            assert_true('step 5: an untyped file with foreign front matter has no link read',
                        re.search(r'^\s*link\.', printed, re.M) is None, printed)
            os.remove(path)
            os.rmdir(os.path.dirname(path))

        # Step 6.
        result = run(used(16).strip())
        cut('step 6: what the taxonomy decided', result.stdout, 17)
        whole('step 6: the document the verb wrote',
              run('cat docs/decisions/0001-store-attempts-in-postgres.md').stdout, 18)

        # Step 7.
        result = run(used(19).strip())
        cut('step 7: the census', result.stdout, 20)
        cut('step 7: the coverage line', result.stdout, 21)
        whole('step 7: grep check instances',
              run("headwater check 2>/dev/null | grep 'check instances'").stdout, 21)

        # Step 8. `headwater check` already wrote the cache's own ignore file
        # by step 7, so this step is one commit and no more.
        for command in used(22).strip('\n').split('\n'):
            run(command)
        log = run('git log --oneline').stdout.strip()
        assert_true('step 8: one commit',
                    len(log.split('\n')) == 1 and log.endswith('A first governed corpus'), log)
        whole('step 8: git ls-files .headwater',
              run("git ls-files .headwater ':!.headwater/packages'").stdout, 23)
        # Held to the file on disk rather than to a copy of it: the pattern the
        # page claims the run wrote is read back from the run's own tree.
        ignore = os.path.join(cwd['at'], '.headwater/cache/.gitignore')
        compare('step 8: the cache excludes itself', open(ignore).read(),
                '*\n!.gitignore\n', today)

        # Step 9.
        result = run(used(24).strip())
        cut('step 9: wrote and edited', result.stdout, 25)
        cut('step 9: the edges it proposed', result.stdout, 26)
        compare('step 9: strict exit',
                run('headwater check --strict > /dev/null 2>&1; echo $?').stdout, '0', today)

        # Step 10.
        # The promotion is an edit the reader makes by hand, as step 4's is, so
        # this makes it. The far half is owed only once the new decision
        # leaves its initial state (HW-DR-0086), which is what the finding
        # below reports.
        path = os.path.join(cwd['at'], 'docs/decisions/0002-deliver-at-least-once.md')
        source = open(path).read()
        assert_true('step 10: the new decision opens at draft',
                    '\nstatus: draft\n' in source, source[:200])
        open(path, 'w').write(source.replace('\nstatus: draft\n', '\nstatus: current\n', 1))
        result = run(used(27).strip())
        cut('step 10: the finding', result.stdout, 28)
        cut('step 10: the head of the register', result.stdout, 29)
        cut('step 10: the first rule that reaches no obligation', result.stdout, 30)
        # The page's own check names the `31 obligations:` line of the register block,
        # which is the second line of it.
        compare('step 10: grep obligations:',
                run("headwater check 2>/dev/null | grep 'obligations:'").stdout,
                blocks[29].strip('\n').split('\n')[1], today)
        compare('step 10: strict exit',
                run('headwater check --strict > /dev/null 2>&1; echo $?').stdout, '1', today)

        # Step 11.
        result = run(used(31).strip())
        cut('step 11: the fix account, on standard error', result.stderr, 32)
        compare('step 11: strict exit',
                run('headwater check --strict > /dev/null 2>&1; echo $?').stdout, '0', today)
        whole('step 11: the repaired front matter',
              run("grep -A2 '^relations:' docs/decisions/"
                  "0001-store-attempts-in-postgres.md").stdout, 33)

        # Step 12.
        whole('step 12: explain', run(used(34).strip()).stdout, 35)

        # Step 13.
        whole('step 13: route', run(used(36).strip()).stdout, 37)

        # Step 14. Pinning the digest in step 3 already carried this corpus onto
        # `L0` and `L1`, unlike the copy route the page used to take, so the
        # only gap left here is `projections.current`. The version is the one
        # step 4 read out of block 8, never a literal here: a literal is a
        # second copy of the pin, and one stayed behind when the page moved
        # (#1341).
        result = run(used(38).strip())
        cut('step 14: the levels', result.stdout, 39)
        for command in used(40).strip('\n').split('\n'):
            run(command)
        pinned = lines[1][len('  version: '):]
        compare("step 14: grep 'L2'",
                run("headwater conformance 2>/dev/null | grep 'L2'").stdout,
                '  L2 Regenerated — reached, 4 of 4 rules met\n'
                'L2 reached, against headwater/standard ' + pinned, today)

        # Where to go next.
        assert_true('where to go next: headwater infer exits 0',
                    run(used(41).strip()).returncode == 0)

        # #933: `COMMAND_BLOCK_INDICES` is what `adopter_interface.py` trusts
        # to know which blocks of this page are commands. Tying it to what
        # this run actually executed, rather than leaving the two to agree
        # by hand, is what makes a silent drift between them fail here
        # instead of under-scanning there. Block 0 (the release download) is the
        # one command this script is told never to run, so it is added back
        # rather than executed.
        assert_true('every index COMMAND_BLOCK_INDICES names was run, and no other',
                    executed | {0} == COMMAND_BLOCK_INDICES,
                    f'executed {sorted(executed | {0})}, declared '
                    f'{sorted(COMMAND_BLOCK_INDICES)}')
    finally:
        # #977: `integrations/site-generator/fixtures/build-site.sh` builds a
        # site from the corpus this run finished with. Opting in with
        # `HEADWATER_TUTORIAL_KEEP=<dir>` copies that corpus to `<dir>` before
        # the scratch directory goes, so the site fixture needs no second
        # fetch of the package. `<dir>` must not exist yet. A copy that fails
        # is reported and does not replace the tutorial's own verdict, and the
        # site fixture then refuses the missing corpus by name.
        keep = os.environ.get('HEADWATER_TUTORIAL_KEEP')
        if keep:
            try:
                shutil.copytree(os.path.join(scratch, 'headwater-tutorial'), keep, symlinks=True)
            except OSError as error:
                print(f'tutorial: HEADWATER_TUTORIAL_KEEP: could not copy the corpus to {keep}: {error}',
                      file=sys.stderr)
        shutil.rmtree(scratch, ignore_errors=True)

    print()
    print(f'{checks} claims, {len(failures)} failed')
    for failure in failures:
        print(' - ' + failure)
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
