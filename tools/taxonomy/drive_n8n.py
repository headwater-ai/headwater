#!/usr/bin/env python3
"""Run every n8n fixture corpus by the commands its own README prints, and diff the result against the figures that README states.

Three READMEs under `docs/taxonomies/*/fixtures/n8n/` each carry a *How to run this corpus* block and a *What a run reports* paragraph. The block is the recipe a reader types; the paragraph is a claim about this engine. Neither re-derives, and both went stale unseen: all three recipes refused at `headwater taxonomy resolve` for four minor versions of the vendored package before anything ran them.

Nothing here carries a second copy of a figure. Every expected value is parsed out of the README, so a number this file holds is a number a reader reads.

It holds one thing more: no README states an aggregate check-instance count outside *What a run reports*, the one section it diffs, and the evaluation `docs/evaluations/n8n-worked-example.md`, which has no such section, states none at all. That count moves with every rule a release adds. Two copies of it in the design-spec probe arms read 6 and 26 when a run reported 7 and 31, and all seven on the evaluation were wrong when this guard first read it (#1452).

And it holds the evaluation's figures transitively, page to README to run. Each *What the run reported* block on the evaluation is held against the README it links, and the totals of *The count* and the shelf-shape table against the design-spec README. That README moved to 13 findings at headwater/standard 4.3.0 while the evaluation still read 12 in six places (#1568).

With `HEADWATER_BLESS` set it writes as well as holds. It sets each held figure of *What a run reports* to the value the run reports, then each held figure of the evaluation to the value its README now states, prints each figure it changed as `old -> new`, and then runs every arm of a normal run over the written files. It writes no figure the hold does not read, and it refuses, writing nothing to that file, where the sentence itself would have to change: a zero-by-default figure the section does not state and the run reports as non-zero, an `all N of them errors` sentence when errors no longer equal findings, and an evaluation row whose arithmetic no longer adds up. It refuses to run under `CI`, where a write would hide the mismatch this job exists to catch. The bless round-trip arm holds that a write corrects each planted figure and changes no other byte (#2165).
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile

SHIM = """#!/bin/sh
n=$(ls "$HW_LOG" | grep -c '\\.argv$' || true)
i=$(printf '%03d' "$n")
printf '%s\\n' "$@" > "$HW_LOG/$i.argv"
"$HW_BIN" "$@" > "$HW_LOG/$i.out" 2> "$HW_LOG/$i.err"
s=$?
printf '%s\\n' "$s" > "$HW_LOG/$i.status"
cat "$HW_LOG/$i.out"
cat "$HW_LOG/$i.err" >&2
exit $s
"""

# Each entry is (label, regex over the README's *What a run reports* section).
# A label absent from the section is expected to be zero, which is how a corpus
# with nothing excluded states it.
FIGURES = [
    ("files under the corpus root", r"\b(\d+) files under the corpus root\b"),
    ("typed", r"\b(\d+) typed\b"),
    ("excluded", r"\b(\d+) excluded\b"),
    ("checked", r"\b(\d+) checked\b"),
    ("check instances", r"\b(\d+) check instances\b"),
    ("findings", r"\b(\d+) findings\b"),
    ("errors", r"\ball (\d+) of them errors\b|\b(\d+) of them errors\b"),
    ("warnings", r"\b(\d+) warnings\b"),
    ("census kind count", r"The census reads \*{0,2}(\d+)\*{0,2} `\w+`"),
    ("census kind", r"The census reads \*{0,2}\d+\*{0,2} `(\w+)`"),
    ("graph nodes", r"The graph reads \*{0,2}(\d+)\*{0,2} nodes"),
    ("declared edge halves", r"\b(\d+)\*{0,2} declared edge halves\b"),
    ("unresolved prose links", r"\b(\d+)\*{0,2} prose links? that did not resolve\b"),
    ("strict exit status", r"`headwater check --strict` exits \*{0,2}(\d+)"),
]

ZERO_BY_DEFAULT = {"excluded", "warnings"}


class Mismatch(Exception):
    pass


def section(text, heading):
    """The body of one `##` section of a Markdown document, heading excluded."""
    out, taking = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            if taking:
                break
            taking = line[3:].strip() == heading
            continue
        if taking:
            out.append(line)
    if not taking and not out:
        raise Mismatch("no `## %s` section" % heading)
    return "\n".join(out)


def section_span(text, heading):
    """The character offsets of the body `section` returns, so that a write can replace a span inside it.

    It ends where `section` ends, at the next `##` heading, so a match inside
    the span is the match `section` and `stated_figures` read.
    """
    start, pos, taking = None, 0, False
    for line in text.splitlines(keepends=True):
        if line.startswith("## "):
            if taking:
                return start, pos
            taking = line[3:].strip() == heading
            if taking:
                start = pos + len(line)
        pos += len(line)
    if not taking:
        raise Mismatch("no `## %s` section" % heading)
    return start, pos


def indented_block(body):
    """The first four-space-indented code block of a section, dedented."""
    lines, out, taking = body.splitlines(), [], False
    for line in lines:
        if line.startswith("    "):
            taking = True
            out.append(line[4:])
        elif taking and not line.strip():
            out.append("")
        elif taking:
            break
    while out and not out[-1].strip():
        out.pop()
    if not out:
        raise Mismatch("no indented command block")
    return "\n".join(out)


def stated_figures(readme_text):
    body = section(readme_text, "What a run reports")
    stated = {}
    for label, pattern in FIGURES:
        m = re.search(pattern, body)
        if m is None:
            if label in ZERO_BY_DEFAULT:
                stated[label] = "0"
            continue
        stated[label] = next(g for g in m.groups() if g is not None)
    missing = [l for l, _ in FIGURES if l not in stated]
    if missing:
        raise Mismatch("the section states no " + ", no ".join(missing))
    return stated


def measured_figures(report, strict_status):
    """Read the same figures out of what `headwater check` printed.

    **A pattern that misses is an error and never a zero.** Two lines of this
    report are genuinely absent when their value is zero: the census omits
    `excluded` and the findings block omits a severity nobody hit. Every other
    line is printed whatever the count, `  0 findings` included, which
    `engine/crates/cli/tests/interface_contract.rs` holds. So `absent` is a
    reading only where the engine really omits, and each of the two is then
    held by arithmetic below rather than trusted. A report whose layout moved
    under this parser fails the job; it does not read as a corpus with nothing
    in it, which would be a suite reporting green on an input it never found.
    """

    def one(pattern, absent=None):
        m = re.search(pattern, report, re.M)
        if m is None:
            if absent is None:
                raise Mismatch("the run printed no line matching `%s`, so this suite cannot read that figure. "
                               "The report layout moved, or the run is not the run this parser was written for." % pattern)
            return absent
        return m.group(1)

    def total(pattern):
        return sum(int(m) for m in re.findall(pattern, report, re.M))

    kind = re.search(r"^\s+\d+ typed (\w+)$", report, re.M)
    if kind is None:
        raise Mismatch("the census named no typed kind")
    measured = {
        "files under the corpus root": one(r"^\s+(\d+) files under the corpus root$"),
        "typed": one(r"^\s+(\d+) typed$"),
        # Omitted when zero, and held by the census arithmetic below.
        "excluded": one(r"^\s+(\d+) excluded$", "0"),
        "checked": one(r"^\s+\d+ seen, \d+ classified, (\d+) checked, \d+ check instances$"),
        "check instances": one(r"^\s+\d+ seen, \d+ classified, \d+ checked, (\d+) check instances$"),
        "findings": one(r"^\s+(\d+) findings$"),
        # Omitted when zero, and held by the severity arithmetic below.
        "errors": one(r"^\s+(\d+) . error$", "0"),
        "warnings": one(r"^\s+(\d+) . warn$", "0"),
        "census kind count": one(r"^\s+(\d+) typed \w+$"),
        "census kind": kind.group(1),
        "graph nodes": one(r"^\s+(\d+) nodes, \d+ declared edge halves$"),
        "declared edge halves": one(r"^\s+\d+ nodes, (\d+) declared edge halves$"),
        "unresolved prose links": one(r"^\s+(\d+) prose links? that did not resolve$"),
        "strict exit status": str(strict_status),
    }

    # The two omitted-when-zero readings, checked against a line that is always
    # printed. A layout change that silences `excluded` or a severity does not
    # reach a README comparison as a zero; it fails here naming both sides.
    untyped = total(r"^\s+(\d+) untyped$")
    parts = int(measured["typed"]) + int(measured["excluded"]) + untyped
    if parts != int(measured["files under the corpus root"]):
        raise Mismatch("the census reports %s files under the corpus root and %d typed, excluded and untyped between them, "
                       "so this suite did not read every census line"
                       % (measured["files under the corpus root"], parts))
    by_severity = total(r"^\s+(\d+) . (?:error|warn|advice)$")
    if by_severity != int(measured["findings"]):
        raise Mismatch("the run reports %s findings and %d of them by severity, "
                       "so this suite did not read every severity line"
                       % (measured["findings"], by_severity))
    return measured


def run_recipe(root, readme_path, binary, scratch):
    """Run the README's own command block, and return its `check` report plus the strict exit status."""
    body = section(open(readme_path, encoding="utf-8").read(), "How to run this corpus")
    block = indented_block(body)

    log = os.path.join(scratch, "log")
    shim = os.path.join(scratch, "shim")
    tmp = os.path.join(scratch, "tmp")
    for d in (log, shim, tmp):
        os.makedirs(d)
    path = os.path.join(shim, "headwater")
    with open(path, "w", encoding="utf-8") as f:
        f.write(SHIM)
    os.chmod(path, 0o755)

    env = dict(os.environ, HW_LOG=log, HW_BIN=binary, TMPDIR=tmp,
               PATH=shim + os.pathsep + os.environ["PATH"])
    done = subprocess.run(["sh", "-e"], input=block, cwd=root, env=env,
                          text=True, capture_output=True)

    invocations = []
    for name in sorted(os.listdir(log)):
        if not name.endswith(".argv"):
            continue
        i = name[:-5]
        argv = open(os.path.join(log, name), encoding="utf-8").read().split("\n")[:-1]
        status = int(open(os.path.join(log, i + ".status"), encoding="utf-8").read())
        out = open(os.path.join(log, i + ".out"), encoding="utf-8").read()
        err = open(os.path.join(log, i + ".err"), encoding="utf-8").read()
        invocations.append((argv, status, out, err))

    for argv, status, _, err in invocations:
        if status != 0:
            raise Mismatch("the README's own command `headwater %s` exits %d, so the recipe this page prints does not run:\n%s"
                           % (" ".join(argv), status, err.strip()))
    if done.returncode != 0:
        raise Mismatch("the README's command block exits %d:\n%s" % (done.returncode, done.stderr.strip()))

    check = [(a, o) for a, _, o, _ in invocations if a[:1] == ["check"]]
    if len(check) != 1:
        raise Mismatch("the block runs `headwater check` %d times, and this suite reads one" % len(check))
    argv, report = check[0]
    strict = subprocess.run([binary] + argv + ["--strict"], capture_output=True, text=True, env=env)
    return report, strict.returncode


def compare(name, readme_path, stated, measured):
    """Every difference, each naming the file, the figure and both values."""
    return ["%s: the README states %s %s, and the run reports %s; re-record it with `%s`"
            % (readme_path, stated[label], label, measured[label], BLESS)
            for label, _ in FIGURES if stated[label] != measured[label]]


def provoke_pin(root, readme_path, binary, scratch):
    """Arm 7. A fixture `taxonomy.yml` naming a version the vendored package no longer carries must fail this job rather than a reader."""
    fixture = os.path.dirname(readme_path)
    tree = os.path.join(scratch, "pin")
    shutil.copytree(root, tree, symlinks=True,
                    ignore=shutil.ignore_patterns(".git", "target", "node_modules"))
    pin = os.path.join(tree, os.path.relpath(fixture, root), ".headwater", "taxonomy.yml")
    text = open(pin, encoding="utf-8").read()
    bumped = re.sub(r"(?m)^(\s+version: )\d+\.\d+\.\d+$", r"\g<1>0.0.1", text, count=1)
    if bumped == text:
        raise Mismatch("%s declares no package version to provoke" % pin)
    open(pin, "w", encoding="utf-8").write(bumped)
    try:
        run_recipe(tree, os.path.join(tree, os.path.relpath(readme_path, root)),
                   binary, os.path.join(scratch, "pin-run"))
    except Mismatch as e:
        if "taxonomy resolve" in str(e) and "0.0.1" in str(e):
            return
        raise Mismatch("a wrong version pin failed for the wrong reason: %s" % e)
    raise Mismatch("a fixture pinned to a version the package does not carry ran green, so the job does not hold the pin")


def provoke_figure(name, readme_path, stated, measured):
    """Arm 5. An edited figure must fail this job naming the file and both values, and the command that re-records it."""
    label = "excluded" if name == "design-spec" else "findings"
    wrong = dict(stated, **{label: str(int(stated[label]) + 7)})
    problems = compare(name, readme_path, wrong, measured)
    named = [p for p in problems if label in p and wrong[label] in p and measured[label] in p and BLESS in p]
    if not named:
        raise Mismatch("an edited `%s` figure in %s did not fail this suite naming the file and both values; got %r"
                       % (label, readme_path, problems))


BLESS = "HEADWATER_BLESS=1 sh tools/taxonomy/n8n-fixtures.sh"


def splice(text, edits):
    """`text` with each (start, end, value) span replaced, the spans read on `text` itself."""
    for start, end, value in sorted(edits, reverse=True):
        text = text[:start] + value + text[end:]
    return text


def write_figures(rel, text, measured):
    """`text` with each held figure of `## What a run reports` set to the value the run reports, and each (figure, old, new) it changed.

    It replaces the capture group of the first match of each pattern in the
    section, the one `stated_figures` reads, and no other byte. Where the
    sentence itself would have to change it raises `Mismatch` naming `rel` and
    every such figure, and the caller writes nothing to that file.
    """
    start, end = section_span(text, HELD_SECTION)
    body = text[start:end]
    edits, refusals, changed = [], [], []
    for label, pattern in FIGURES:
        want = measured[label]
        m = re.search(pattern, body)
        if m is None:
            if label in ZERO_BY_DEFAULT and want != "0":
                refusals.append("the section states no %s and the run reports %s, so a sentence has to say so" % (label, want))
            elif label not in ZERO_BY_DEFAULT:
                refusals.append("the section states no %s to write" % label)
            continue
        g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
        if label == "errors" and g == 1 and want != measured["findings"]:
            refusals.append("the section says all %s findings are errors, and the run reports %s findings and %s errors, so the sentence has to change"
                            % (m.group(g), measured["findings"], want))
            continue
        if m.group(g) != want:
            edits.append((start + m.start(g), start + m.end(g), want))
            changed.append((label, m.group(g), want))
    if refusals:
        raise Mismatch("%s: a bless refuses to write this file: %s" % (rel, "; ".join(refusals)))
    # No re-read here: a bless runs the whole hold over what it wrote, and
    # that compares every figure with the run.
    return splice(text, edits), changed


def write_evaluation(text, readmes):
    """`text` with each held figure of the evaluation set to the value its README states, and each (figure, old, new) it changed.

    `readmes` maps each README's path to its `stated_figures`. Each `What the
    run reported` block takes its `PAGE_FIGURES` from the README it links, and
    each `COUNT_FIGURES` match of `## The count` takes the design-spec
    findings. A `--fix` row or an `Already caught by` row that no longer adds up
    after the write, or an `all N of them errors` sentence when errors no
    longer equal findings, raises `Mismatch`, because a person rewrites it.
    """
    lines = text.split("\n")
    edits, refusals, changed = {}, [], []

    def put(n, m, g, value, label):
        if m.group(g) != value:
            edits.setdefault(n, []).append((m.start(g), m.end(g), value))
            changed.append(("%d: %s" % (n, label), m.group(g), value))

    blocks = headed_blocks(text)
    for _, heading, _, body in blocks:
        if heading != SUMMARY:
            continue
        link = next((FIXTURE_LINK.search(l) for _, l in body if FIXTURE_LINK.search(l)), None)
        if link is None:
            continue
        rel = os.path.normpath(os.path.join(os.path.dirname(os.path.dirname(EVALUATION)), link.group(1)))
        theirs = readmes.get(rel)
        if theirs is None:
            refusals.append("a `%s` block links %s, whose figures this bless did not read" % (SUMMARY, rel))
            continue
        patterns = dict(FIGURES)
        for label in PAGE_FIGURES:
            hit = next(((n, m) for n, l in body for m in [re.search(patterns[label], l)] if m), None)
            if hit is None:
                continue
            n, m = hit
            g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
            if label == "errors" and g == 1 and theirs["errors"] != theirs["findings"]:
                refusals.append("line %d says all findings are errors, and %s states %s findings and %s errors"
                                % (n, rel, theirs["findings"], theirs["errors"]))
                continue
            put(n, m, g, theirs[label], label)

    findings = readmes[DESIGN_SPEC_README]["findings"]
    fixes, needing, caught, raised, neither = [], [], [], [], []
    for _, _, h2, body in blocks:
        if h2 != COUNT_SECTION:
            continue
        for n, line in body:
            for name, pattern in COUNT_FIGURES.items():
                for m in pattern.finditer(line):
                    put(n, m, 1, findings, name)
                    {"the `needing` row": needing, "the `Findings raised` row": raised,
                     "the `Caught by neither` row": neither}.get(name, []).append(int(findings))
            m = FIX_ROW.match(line)
            if m:
                fixes.append((n, int(m.group(1))))
            m = CAUGHT_ROW.match(line)
            if m:
                caught.append((n, m.group(1), int(m.group(2))))
    for n, fixed in fixes:
        if needing and fixed + needing[0] != int(findings):
            refusals.append("line %d, the `--fix` row, states %d written by `headwater check --fix`, and with %d needing a change that is not the %s findings it must add up to"
                            % (n, fixed, needing[0], findings))
    if caught and raised and neither and raised[0] - sum(v for _, _, v in caught) != neither[0]:
        refusals.append("lines %s, the `Already caught by` rows, state %s caught, and %d raised less those is not %d caught by neither"
                        % (" and ".join(str(n) for n, _, _ in caught), " and ".join(str(v) for _, _, v in caught), raised[0], neither[0]))
    if refusals:
        raise Mismatch("%s: a bless refuses to write this page: %s" % (EVALUATION, "; ".join(refusals)))
    for n, spans in edits.items():
        lines[n - 1] = splice(lines[n - 1], spans)
    return "\n".join(lines), changed


def refused(write, *args):
    """The message a write refuses with, or None when it writes."""
    try:
        write(*args)
    except Mismatch as e:
        return str(e)
    return None


def plant(rel, text, label, value):
    """`text` with the held `label` figure of its section set to `value`, by the guard's own first-match reading."""
    start, end = section_span(text, HELD_SECTION)
    m = re.search(dict(FIGURES)[label], text[start:end])
    if m is None:
        raise Mismatch("%s states no %s to plant a wrong value in" % (rel, label))
    g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
    return text[:start + m.start(g)] + value + text[start + m.end(g):]


def skeleton(text):
    """`text` with each held figure of `## What a run reports` replaced by a mark, read the way `stated_figures` reads it.

    Two pages with one skeleton differ in held figures and in nothing else.
    """
    start, end = section_span(text, HELD_SECTION)
    spans = []
    for _, pattern in FIGURES:
        m = re.search(pattern, text[start:end])
        if m:
            g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
            spans.append((start + m.start(g), start + m.end(g), "\0"))
    return splice(text, spans)


def evaluation_skeleton(text):
    """The evaluation with each figure the hold reads replaced by a mark, read the way `evaluation_figure_problems` reads it."""
    lines = text.split("\n")
    spans = {}
    blocks = headed_blocks(text)
    patterns = dict(FIGURES)
    for _, heading, _, body in blocks:
        if heading != SUMMARY:
            continue
        for label in PAGE_FIGURES:
            hit = next(((n, m) for n, l in body for m in [re.search(patterns[label], l)] if m), None)
            if hit:
                n, m = hit
                g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
                spans.setdefault(n, []).append((m.start(g), m.end(g), "\0"))
    for _, _, h2, body in blocks:
        if h2 == COUNT_SECTION:
            for n, line in body:
                for pattern in COUNT_FIGURES.values():
                    spans.setdefault(n, []).extend((m.start(1), m.end(1), "\0") for m in pattern.finditer(line))
    for n, edits in spans.items():
        lines[n - 1] = splice(lines[n - 1], edits)
    return "\n".join(lines)


def provoke_bless(name, rel, text, measured):
    """Arm 6, on one README. A write over planted wrong figures must give the bytes a write over the page gives.

    `check instances` is one more in every README, because every new rule moves
    it; `findings` is seven more in design-spec, and the census kind is `zzz` in
    standards-spec. The arm compares with a write over the page as it stands,
    not with the page, so it stays valid on a tree whose figures are stale.
    Then two refusals: a zero-by-default `warnings` the section no longer
    states while the run reports some, and an `all N of them errors` sentence
    when the run reports fewer errors than findings. Each must name the file
    and the figure.
    """
    want = write_figures(rel, text, measured)[0]
    planted = plant(rel, text, "check instances", str(int(measured["check instances"]) + 1))
    labels = ["check instances"]
    if name == "design-spec":
        planted = plant(rel, planted, "findings", str(int(measured["findings"]) + 7))
        labels.append("findings")
    if name == "standards-spec":
        planted = plant(rel, planted, "census kind", "zzz")
        labels.append("census kind")
    got = write_figures(rel, planted, measured)[0]
    if got != want:
        raise Mismatch("the planted %s figures in %s were not corrected, or the write changed other text: the write over the planted page and the write over the page differ"
                       % (" and ".join("`%s`" % l for l in labels), rel))
    # The comparison above cannot see a write that changes the same other text
    # on both sides, such as a history sentence that repeats a pattern.
    if skeleton(got) != skeleton(planted):
        raise Mismatch("a bless of %s changed text outside the held figures of `## %s`" % (rel, HELD_SECTION))

    start, end = section_span(text, HELD_SECTION)
    m = re.search(r",? and \d+ warnings|\s*\b\d+ warnings\b", text[start:end])
    silent = text if m is None else text[:start + m.start()] + text[start + m.end():]
    some = dict(measured, warnings=str(max(int(measured["warnings"]), 1)))
    why = refused(write_figures, rel, silent, some)
    if why is None or rel not in why or "warnings" not in why:
        raise Mismatch("a section of %s that states no warnings, over a run that reports %s, was not refused naming the file and `warnings`; got %r"
                       % (rel, some["warnings"], why))

    if re.search(r"\ball \d+ of them errors\b", text[start:end]):
        fewer = dict(measured, errors=str(int(measured["findings"]) - 1))
        why = refused(write_figures, rel, text, fewer)
        if why is None or rel not in why or "errors" not in why:
            raise Mismatch("an `all N of them errors` sentence in %s, over a run with fewer errors than findings, was not refused naming the file and `errors`; got %r"
                           % (rel, why))


def provoke_bless_evaluation(text, readmes):
    """Arm 6, on the evaluation, and the refusal under `CI`.

    A wrong `findings` in the design-spec summary block and a wrong `honest
    total is N` must be corrected with no other byte moved; a `--fix` row that
    no longer adds up must be refused naming the evaluation and the row, and
    so must an `Already caught by` row, and an `all N of them errors`
    sentence over a README whose errors no longer equal its findings; and
    `HEADWATER_BLESS=1 CI=true` must exit 2.
    """
    want = write_evaluation(text, readmes)[0]
    findings = int(readmes[DESIGN_SPEC_README]["findings"])
    blocks = headed_blocks(text)
    lines = text.split("\n")
    summary = next((b for b in blocks if b[1] == SUMMARY and any(FIXTURE_LINK.search(l) and DESIGN_SPEC_README.endswith(FIXTURE_LINK.search(l).group(1)) for _, l in b[3])), None)
    if summary is None:
        raise Mismatch("%s has no `%s` block linking %s to plant a wrong figure in" % (EVALUATION, SUMMARY, DESIGN_SPEC_README))
    hit = next(((n, m) for n, l in summary[3] for m in [re.search(dict(FIGURES)["findings"], l)] if m), None)
    total = next(((n, m) for _, _, h2, body in blocks if h2 == COUNT_SECTION
                  for n, l in body for m in [COUNT_FIGURES["an `honest total is N` sentence"].search(l)] if m), None)
    if hit is None or total is None:
        raise Mismatch("%s states no design-spec `findings` or no `honest total is N` to plant a wrong value in" % EVALUATION)
    for (n, m), value in ((hit, findings + 7), (total, findings + 3)):
        line = lines[n - 1]
        lines[n - 1] = line[:m.start(1)] + str(value) + line[m.end(1):]
    got = write_evaluation("\n".join(lines), readmes)[0]
    if got != want:
        raise Mismatch("the planted design-spec `findings` and `honest total is N` figures in %s were not corrected, or the write changed other text"
                       % EVALUATION)
    planted = "\n".join(lines)
    if evaluation_skeleton(got) != evaluation_skeleton(planted):
        raise Mismatch("a bless of %s changed text outside the figures the hold reads" % EVALUATION)

    lines = text.split("\n")
    fix = next((i for i, l in enumerate(lines) if FIX_ROW.match(l)), None)
    if fix is None:
        raise Mismatch("%s has no `--fix` row to break" % EVALUATION)
    m = FIX_ROW.match(lines[fix])
    lines[fix] = lines[fix][:m.start(1)] + str(int(m.group(1)) + 1) + lines[fix][m.end(1):]
    why = refused(write_evaluation, "\n".join(lines), readmes)
    if why is None or EVALUATION not in why or "--fix" not in why:
        raise Mismatch("a `--fix` row in %s that no longer adds up was not refused naming the page and the row; got %r" % (EVALUATION, why))

    lines = text.split("\n")
    row = next((i for i, l in enumerate(lines) if CAUGHT_ROW.match(l)), None)
    if row is None:
        raise Mismatch("%s has no `Already caught by` row to break" % EVALUATION)
    m = CAUGHT_ROW.match(lines[row])
    lines[row] = lines[row][:m.start(2)] + str(int(m.group(2)) + 1) + lines[row][m.end(2):]
    why = refused(write_evaluation, "\n".join(lines), readmes)
    if why is None or EVALUATION not in why or "Already caught by" not in why:
        raise Mismatch("an `Already caught by` row in %s that no longer adds up was not refused naming the page and the row; got %r" % (EVALUATION, why))

    if re.search(r"\ball \d+ of them errors\b", "\n".join(l for _, l in summary[3])):
        fewer = dict(readmes, **{DESIGN_SPEC_README: dict(readmes[DESIGN_SPEC_README], errors=str(findings - 1))})
        why = refused(write_evaluation, text, fewer)
        if why is None or EVALUATION not in why or "all findings are errors" not in why:
            raise Mismatch("an `all N of them errors` sentence in %s, over a README with fewer errors than findings, was not refused naming the page; got %r" % (EVALUATION, why))

    # An empty root, so a driver that lost the refusal finds no corpus and exits
    # 1 at once, rather than blessing this checkout or running this arm again.
    empty = tempfile.mkdtemp(prefix="hw-n8n-ci-")
    try:
        ci = subprocess.run([sys.executable, os.path.abspath(__file__), empty], capture_output=True, text=True,
                            env=dict(os.environ, HEADWATER_BLESS="1", CI="true"))
    finally:
        shutil.rmtree(empty, ignore_errors=True)
    if ci.returncode != 2:
        raise Mismatch("`HEADWATER_BLESS=1 CI=true` exits %d, and a bless under CI must exit 2; stderr: %s" % (ci.returncode, ci.stderr.strip()))


HELD_SECTION = "What a run reports"
# Every form a page writes the count in: the singular, because an arm of one
# instance is a count that moves like any other; a number with a thousands
# separator, read whole so the finding names the number the page states; a
# number in bold or italic, which this corpus writes; a whole count inside a code
# span; and a hyphen or a run of spaces between the words. A number that is the
# tail of a word, as in `x12`, is not a count, and arm 8 holds both of the last
# two directions (#1561).
#
# The regex does not read four forms, and they are out of scope: a count in
# words ("eight check instances"); a capitalized "Check"; a count split across
# two lines, because the guard reads one line at a time; and a code span around
# the number or the words alone (`` `8` check instances ``). No page of the
# three corpora writes any of them, and a page that did would state a count that
# this guard does not name.
AGGREGATE_COUNT = re.compile(r"(?<![\w,])[*_]*\d(?:[\d,]*\d)?[*_]*\s+check[\s-]+instances?\b")


# The one page outside the three READMEs that restates their counts. It has no
# held section, so every count on it is unheld.
EVALUATION = "docs/evaluations/n8n-worked-example.md"
# The README whose run the evaluation's `## The count` restates.
DESIGN_SPEC_README = "docs/taxonomies/design-spec/fixtures/n8n/README.md"
# The heading of each block on the evaluation that summarizes one README's run.
SUMMARY = "What the run reported"


def unheld_counts(text, held=HELD_SECTION):
    """Every aggregate check-instance count outside the held section, as (line number, match).

    With `held` None the page has no held section, and every count on it is unheld.

    The count moves with every rule a release adds, and this job diffs it only
    inside *What a run reports*. A copy anywhere else goes stale unseen, which is
    how the shelf-removed and narrow-pattern arms came to read 6 and 26 when a
    run reported 7 and 31 (#1452). So the page states the count once, where this
    job holds it, and states each probe arm without it.
    """
    found, heading = [], None
    for n, line in enumerate(text.splitlines(), 1):
        if line.startswith("## "):
            heading = line[3:].strip()
            continue
        if held is not None and heading == held:
            continue
        found += [(n, m.group(0)) for m in AGGREGATE_COUNT.finditer(line)]
    return found


def unheld_problems(rel, text, held=HELD_SECTION):
    where = "outside `## %s`, where" % held if held is not None else "on a page where"
    return ["%s:%d: states `%s` %s no job holds it; state it without the number"
            % (rel, n, match, where) for n, match in unheld_counts(text, held)]


# The figures a `What the run reported` block on the evaluation states. It
# states no check instances, census or graph, which move with every release.
PAGE_FIGURES = ("files under the corpus root", "typed", "excluded", "checked",
                "findings", "errors", "strict exit status")
# Each form `## The count` writes the design-spec total under the entry alone
# in, by name. A row must be present; a sentence is held wherever it stands.
COUNT_FIGURES = {
    "the `Findings raised` row": re.compile(r"^\| Findings raised \| (\d+) \|"),
    "the `Caught by neither` row": re.compile(r"^\| Caught by neither \| (\d+) \|"),
    "the `needing` row": re.compile(r"^\| Of those, needing [^|]*\| (\d+) \|"),
    "a `catches 0 of the N` sentence": re.compile(r"\bcatches 0 of the (\d+)\b"),
    "an `honest total is N` sentence": re.compile(r"\bhonest total is (\d+)\b"),
}
COUNT_ROWS = ("the `Findings raised` row", "the `Caught by neither` row", "the `needing` row")
# The `--fix` row states no total, so it is held by the table's own arithmetic:
# written by `--fix` plus needing a change is every finding.
FIX_ROW = re.compile(r"^\| Of those, written by `headwater check --fix` \| (\d+) \|")
# The two `Already caught by` rows state no total either, and the README states
# neither tool. So the table's other sum holds them: raised less what each tool
# caught is what neither caught.
CAUGHT_ROW = re.compile(r"^\| Already caught by `([\w-]+)` \| (\d+) \|")
COUNT_SECTION = "The count"
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})")
SHELF_SECTION = "What shape the shelf declaration had to take"
SHELF_ROW = re.compile(r"^\| `homogeneous: [^|]*\| (\d+)\b")
FIXTURE_LINK = re.compile(
    r"\]\((?:\.\./|https://github\.com/headwater-ai/headwater/blob/main/docs/)"
    r"(taxonomies/[\w-]+/fixtures/n8n/README\.md)"
)


def headed_blocks(text):
    """Every heading of a page as (level, heading, enclosing `##` heading, [(line number, line)]).

    A `#` line inside a fenced code block is a line of that block, not a
    heading, so a shell comment under a section does not end the section.
    """
    blocks, h2, fence = [], None, None
    for n, line in enumerate(text.splitlines(), 1):
        f = FENCE.match(line)
        if fence is None and f:
            fence = f.group(1)
        elif fence is not None and f and f.group(1)[0] == fence[0] and len(f.group(1)) >= len(fence) \
                and not line.strip()[len(f.group(1)):].strip():
            fence = None
        m = re.match(r"^(#{1,6}) (.*)$", line) if fence is None and not f else None
        if m:
            level, heading = len(m.group(1)), m.group(2).strip()
            if level <= 2:
                h2 = heading if level == 2 else None
            blocks.append((level, heading, h2, []))
        elif blocks:
            blocks[-1][3].append((n, line))
    return blocks


def evaluation_figure_problems(root, text):
    """Every design-spec or standards-spec figure the evaluation states that its fixture README does not, and the count held.

    The README's own figures are diffed against a live run, so a figure held
    here is held transitively: page, README, run. Nothing here carries a number.
    Each `What the run reported` block is held against the README it links; the
    `## The count` totals and the shelf-shape table against the design-spec one.
    """
    problems, held, readmes = [], 0, {}

    def figures(rel):
        if rel not in readmes:
            try:
                readmes[rel] = stated_figures(open(os.path.join(root, rel), encoding="utf-8").read())
            except (Mismatch, OSError) as e:
                readmes[rel] = None
                problems.append("%s: holds the figures %s states, and cannot read them: %s" % (rel, EVALUATION, e))
        return readmes[rel]

    def hold(n, label, value, rel, theirs):
        if value != theirs:
            problems.append("%s:%d: states %s %s, and %s states %s" % (EVALUATION, n, label, value, rel, theirs))

    blocks = headed_blocks(text)
    summaries = [b for b in blocks if b[1] == SUMMARY]
    linked = []
    for _, _, _, body in summaries:
        link = next((FIXTURE_LINK.search(l) for _, l in body if FIXTURE_LINK.search(l)), None)
        first = body[0][0] - 1 if body else 0
        if link is None:
            problems.append("%s:%d: a `%s` block links no fixture README, so this job cannot hold it" % (EVALUATION, first, SUMMARY))
            continue
        rel = os.path.normpath(os.path.join(os.path.dirname(os.path.dirname(EVALUATION)), link.group(1)))
        linked.append(rel)
        theirs = figures(rel)
        if theirs is None:
            continue
        patterns = dict(FIGURES)
        for label in PAGE_FIGURES:
            hit = next(((n, m) for n, l in body for m in [re.search(patterns[label], l)] if m), None)
            if hit is None:
                problems.append("%s:%d: the `%s` block states no %s, which this job holds" % (EVALUATION, first, SUMMARY, label))
                continue
            n, m = hit
            hold(n, label, next(g for g in m.groups() if g is not None), rel, theirs[label])
            held += 1
    # The denominator: the design-spec summary is the one `## The count` restates.
    if DESIGN_SPEC_README not in linked:
        problems.append("%s: no `%s` block links %s, which this job holds the page against" % (EVALUATION, SUMMARY, DESIGN_SPEC_README))
    design = figures(DESIGN_SPEC_README)
    if design is None:
        return problems, held

    seen, fixes, needing, caught, rows = set(), [], [], [], {}
    for _, _, h2, body in blocks:
        if h2 != COUNT_SECTION:
            continue
        for n, line in body:
            for name, pattern in COUNT_FIGURES.items():
                for m in pattern.finditer(line):
                    hold(n, "findings", m.group(1), DESIGN_SPEC_README, design["findings"])
                    held += 1
                    seen.add(name)
                    rows.setdefault(name, []).append((n, int(m.group(1))))
                    if name == "the `needing` row":
                        needing.append(int(m.group(1)))
            m = FIX_ROW.match(line)
            if m:
                fixes.append((n, int(m.group(1))))
            m = CAUGHT_ROW.match(line)
            if m:
                caught.append((n, m.group(1), int(m.group(2))))
    raised = rows.get("the `Findings raised` row", [])
    neither = rows.get("the `Caught by neither` row", [])
    if len(caught) != 2 or len(raised) != 1 or len(neither) != 1:
        problems.append("%s: `## %s` carries %d `Already caught by` rows, %d `Findings raised` rows and %d `Caught by neither` rows, and this job holds two, one and one"
                        % (EVALUATION, COUNT_SECTION, len(caught), len(raised), len(neither)))
    else:
        for n, tool, value in caught:
            if raised[0][1] - sum(v for _, _, v in caught) != neither[0][1]:
                problems.append("%s:%d: states %d already caught by `%s`, and the rows do not add up: %d raised, %s caught by the two tools, and %d caught by neither"
                                % (EVALUATION, n, value, tool, raised[0][1], " and ".join(str(v) for _, _, v in caught), neither[0][1]))
            held += 1
    for name in COUNT_ROWS:
        if name not in seen:
            problems.append("%s: `## %s` lacks %s, which this job holds" % (EVALUATION, COUNT_SECTION, name))
    if len(fixes) != 1 or len(needing) != 1:
        problems.append("%s: `## %s` carries %d `--fix` rows and %d `needing` rows, and this job holds one of each"
                        % (EVALUATION, COUNT_SECTION, len(fixes), len(needing)))
    else:
        n, fixed = fixes[0]
        if fixed + needing[0] != int(design["findings"]):
            problems.append("%s:%d: states %d written by `headwater check --fix` and %d needing a change, which add up to %d, and %s states %s findings"
                            % (EVALUATION, n, fixed, needing[0], fixed + needing[0], DESIGN_SPEC_README, design["findings"]))
        held += 1

    # The shelf-shape table restates the README's, row for row.
    ours = [(n, m.group(1)) for _, h, _, body in blocks if h == SHELF_SECTION
            for n, l in body for m in [SHELF_ROW.match(l)] if m]
    readme_text = open(os.path.join(root, DESIGN_SPEC_README), encoding="utf-8").read()
    theirs = [m.group(1) for l in readme_text.splitlines() for m in [SHELF_ROW.match(l)] if m]
    if not ours or len(ours) != len(theirs):
        problems.append("%s: the shelf-shape table has %d rows, and the one in %s has %d"
                        % (EVALUATION, len(ours), DESIGN_SPEC_README, len(theirs)))
    else:
        for (n, value), want in zip(ours, theirs):
            hold(n, "a shelf-shape count of", value, DESIGN_SPEC_README, want)
            held += 1
    return problems, held


PROVOKED_HELD = "A held run reads 8 check instances."
PROVOKED_COUNTS = ("1,055 check instances", "1 check instance", "**12** check-instances", "_3_  check instances",
                   "4 check  instances", "5 check instances")
# Text beside the counts that is not a count, and that the guard must not name.
# `x12` is the tail of a word, so a guard that named `12 check instances` out of
# it has lost the lookbehind that keeps a number whole (#1561).
PROVOKED_NOT_COUNTS = ("x12 check instances",)
# What a guard without that lookbehind would name out of each of them.
MISREAD = ("12 check instances",)
PROVOKED_UNHELD = "A provoked run reads %s, and `5 check instances`, and not %s." % (
    ", ".join(PROVOKED_COUNTS[:-1]), ", ".join(PROVOKED_NOT_COUNTS))


def provoked_readme(text):
    """One README with three counts added, and the line number of the two that must be named.

    A `###` subsection inside the held section carries `8 check instances`, which
    the guard must leave alone, because a `###` does not end a `##` section. The
    first section after the held one carries two counts on one line, which the
    guard must name both of, so the arm also proves that the guard sees where the
    held section ends. A page whose held section is last gets a new section.
    """
    lines = text.splitlines()
    held = [i for i, l in enumerate(lines) if l.startswith("## ") and l[3:].strip() == HELD_SECTION]
    if not held:
        raise Mismatch("no `## %s` section to provoke beside" % HELD_SECTION)
    after = [i for i, l in enumerate(lines) if i > held[0] and l.startswith("## ")]
    if after:
        at = after[0] + 1
        lines[at:at] = ["", PROVOKED_UNHELD]
    else:
        lines += ["", "## A provoked section", "", PROVOKED_UNHELD]
    at = held[0] + 1
    lines[at:at] = ["", "### A provoked subsection", "", PROVOKED_HELD]
    return "\n".join(lines) + "\n", lines.index(PROVOKED_UNHELD) + 1


def provoked_evaluation(text):
    """The evaluation with counts added in two places, and the line numbers that must be named.

    The page has no held section, so a count anywhere on it must be named. One
    line goes before the first `##` heading, where no section has opened yet. The
    other goes under a new `## What a run reports`, the heading a README's held
    section carries, because on this page that heading must hold nothing.
    """
    lines = text.splitlines()
    first = [i for i, l in enumerate(lines) if l.startswith("## ")]
    if not first:
        raise Mismatch("no `##` section to provoke before")
    lines[first[0]:first[0]] = [PROVOKED_UNHELD, ""]
    lines += ["", "## " + HELD_SECTION, "", PROVOKED_UNHELD]
    return "\n".join(lines) + "\n", [first[0] + 1, len(lines)]


def provoke_unheld(root, corpora, scratch):
    """Arm 8. Counts added outside the held section must fail this job, run as `main` runs it, naming each file, line and count.

    It copies the three READMEs and the evaluation into a scratch root, provokes
    each, and runs this file over that root with `--guard-only`, which is `main` up
    to the point where it needs the engine. So the arm holds how `main` uses the
    guard's result, and not only the guard.
    """
    want = []
    rel = EVALUATION
    try:
        text, line_nos = provoked_evaluation(open(os.path.join(root, rel), encoding="utf-8").read())
    except (Mismatch, OSError) as e:
        raise Mismatch("%s: %s" % (rel, e))
    dest = os.path.join(scratch, rel)
    os.makedirs(os.path.dirname(dest))
    open(dest, "w", encoding="utf-8").write(text)
    want += ["%s:%d: states `%s`" % (rel, n, c) for n in line_nos for c in PROVOKED_COUNTS]
    for _, readme_path in corpora:
        rel = os.path.relpath(readme_path, root)
        try:
            text, line_no = provoked_readme(open(readme_path, encoding="utf-8").read())
        except Mismatch as e:
            raise Mismatch("%s: %s" % (rel, e))
        dest = os.path.join(scratch, rel)
        os.makedirs(os.path.dirname(dest))
        open(dest, "w", encoding="utf-8").write(text)
        want += ["%s:%d: states `%s`" % (rel, line_no, c) for c in PROVOKED_COUNTS]
    done = subprocess.run([sys.executable, os.path.abspath(__file__), scratch, "--guard-only"],
                          capture_output=True, text=True)
    missed = [w for w in want if w not in done.stderr]
    # A held count, or text that is not a count, named as one. A guard that
    # dropped the lookbehind names `12 check instances` out of `x12`.
    wrong = [l.strip() for l in done.stderr.splitlines()
             if "8 check instances" in l or any("states `%s`" % m in l for m in MISREAD)]
    if done.returncode != 1 or missed or wrong:
        raise Mismatch("three provoked READMEs and the provoked evaluation exit %d under `--guard-only`; unnamed: %r; a held count or a non-count named: %r"
                       % (done.returncode, missed, wrong))
    # The evaluation's denominator: the same run with the page gone must fail
    # naming it, rather than pass over a page it never read.
    os.remove(os.path.join(scratch, EVALUATION))
    gone = subprocess.run([sys.executable, os.path.abspath(__file__), scratch, "--guard-only"],
                          capture_output=True, text=True)
    if gone.returncode != 1 or "%s: this job holds this page and cannot read it" % EVALUATION not in gone.stderr:
        raise Mismatch("a scratch root without %s exits %d under `--guard-only` and does not name the page"
                       % (EVALUATION, gone.returncode))


def provoke_evaluation_figures(root, corpora, scratch):
    """Arm 9. A design-spec figure on the evaluation that differs from the README must fail this job, run as `main` runs it, naming the page, the line and both values.

    It copies the evaluation and the three READMEs into a scratch root and
    provokes every figure the guard holds, by name and not by position. Each
    of the seven labels of the design-spec summary, and one of the
    standards-spec summary, states more than its README does. Each pattern of
    `## The count` states a figure other than the README's findings: the
    `Findings raised` row one fewer, which is the defect of #1568. The `--fix`
    row breaks the table's arithmetic, and the last row of the shelf-shape table
    states one fewer than the README's row. A fenced block with a `#` comment
    goes in before the `honest total` sentence, and the sentence must still be
    named. A second leg strips the figures out of the design-spec README, and
    the run must fail naming that README rather than pass over figures it never
    read. A third points the page's design-spec summary at a page that is not a
    fixture README, and the run must fail saying that no summary links it. A
    fourth deletes the three held rows of `## The count`, and the run must name
    each one. A fifth raises each `Already caught by` row on its own, and the
    run must name that row because the table no longer adds up. The arm writes its own list of labels and patterns rather than
    reading the guard's, so a label or pattern dropped from the guard is still
    provoked.
    """
    def copy_in(dest_root):
        for rel in [EVALUATION] + [os.path.relpath(p, root) for _, p in corpora]:
            dest = os.path.join(dest_root, rel)
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            shutil.copyfile(os.path.join(root, rel), dest)

    def guard(dest_root):
        return subprocess.run([sys.executable, os.path.abspath(__file__), dest_root, "--guard-only"],
                              capture_output=True, text=True)

    def readme(rel):
        return stated_figures(open(os.path.join(root, rel), encoding="utf-8").read())

    design = readme(DESIGN_SPEC_README)
    findings = design["findings"]
    standards = "docs/taxonomies/standards-spec/fixtures/n8n/README.md"
    checked = readme(standards)["checked"]
    shelf = [m.group(1) for l in open(os.path.join(root, DESIGN_SPEC_README), encoding="utf-8").read().splitlines()
             for m in [SHELF_ROW.match(l)] if m]
    if not shelf:
        raise Mismatch("%s has no shelf-shape table to provoke against" % DESIGN_SPEC_README)
    lines = open(os.path.join(root, EVALUATION), encoding="utf-8").read().splitlines()

    def first(blocks, where, pattern, last=False):
        hits = [n for level, heading, h2, body in blocks if where(level, heading, h2)
                for n, l in body if re.search(pattern, l)]
        if not hits:
            raise Mismatch("%s has no line matching `%s` to provoke" % (EVALUATION, pattern))
        return hits[-1] if last else hits[0]

    in_count = lambda lv, h, h2: h2 == COUNT_SECTION
    # A fence with a shell comment in it, before the sentence it must not hide.
    at = first(headed_blocks("\n".join(lines)), in_count, r"\bhonest total is (\d+)\b") - 1
    lines[at:at] = ["```sh", "# a shell comment, which is not a heading", "```", ""]
    blocks = headed_blocks("\n".join(lines))

    def provoke(n, pattern, value):
        """Write `value` over the first figure `pattern` captures on line `n`."""
        m = re.search(pattern, lines[n - 1])
        g = next(i for i in range(1, len(m.groups()) + 1) if m.group(i) is not None)
        lines[n - 1] = lines[n - 1][:m.start(g)] + value + lines[n - 1][m.end(g):]

    # The arm names what it provokes itself, rather than reading the guard's
    # own lists, so a label or pattern dropped from the guard stays provoked.
    labels = ("files under the corpus root", "typed", "excluded", "checked",
              "findings", "errors", "strict exit status")
    count = [("Findings raised", r"^\| Findings raised \| (\d+) \|"),
             ("Caught by neither", r"^\| Caught by neither \| (\d+) \|"),
             ("needing", r"^\| Of those, needing [^|]*\| (\d+) \|"),
             ("catches", r"\bcatches 0 of the (\d+)\b"),
             ("honest total", r"\bhonest total is (\d+)\b")]
    want, patterns = [], dict(FIGURES)
    for k, label in enumerate(labels):
        n = first(blocks, lambda lv, h, h2: lv == 2 and h == SUMMARY, patterns[label])
        value = str(int(design[label]) + 7 + k)
        provoke(n, patterns[label], value)
        want.append("%s:%d: states %s %s, and %s states %s" % (EVALUATION, n, label, value, DESIGN_SPEC_README, design[label]))
    n = first(blocks, lambda lv, h, h2: lv == 3 and h == SUMMARY, patterns["checked"])
    provoke(n, patterns["checked"], str(int(checked) + 7))
    want.append("%s:%d: states checked %d, and %s states %s" % (EVALUATION, n, int(checked) + 7, standards, checked))
    for k, (name, pattern) in enumerate(count):
        n = first(blocks, in_count, pattern)
        value = str(int(findings) - 1) if name == "Findings raised" else str(int(findings) + 20 + k)
        provoke(n, pattern, value)
        want.append("%s:%d: states findings %s, and %s states %s" % (EVALUATION, n, value, DESIGN_SPEC_README, findings))
    n = first(blocks, in_count, FIX_ROW.pattern)
    provoke(n, FIX_ROW.pattern, "1")
    want.append("%s:%d: states 1 written by `headwater check --fix`" % (EVALUATION, n))
    n = first(blocks, lambda lv, h, h2: h == SHELF_SECTION, SHELF_ROW.pattern, last=True)
    provoke(n, SHELF_ROW.pattern, str(int(shelf[-1]) - 1))
    want.append("%s:%d: states a shelf-shape count of %d, and %s states %s"
                % (EVALUATION, n, int(shelf[-1]) - 1, DESIGN_SPEC_README, shelf[-1]))

    provoked = os.path.join(scratch, "provoked")
    copy_in(provoked)
    open(os.path.join(provoked, EVALUATION), "w", encoding="utf-8").write("\n".join(lines) + "\n")
    done = guard(provoked)
    missed = [w for w in want if w not in done.stderr]
    if done.returncode != 1 or missed:
        raise Mismatch("a provoked evaluation exits %d under `--guard-only`; unnamed: %r" % (done.returncode, missed))

    # The README's denominator: figures this guard cannot read fail the job
    # naming the README, rather than holding the page against nothing.
    blind = os.path.join(scratch, "blind")
    copy_in(blind)
    path = os.path.join(blind, DESIGN_SPEC_README)
    text = open(path, encoding="utf-8").read()
    open(path, "w", encoding="utf-8").write(text.replace("## " + HELD_SECTION, "## A heading this guard does not read"))
    gone = guard(blind)
    named = "%s: holds the figures %s states, and cannot read them" % (DESIGN_SPEC_README, EVALUATION)
    if gone.returncode != 1 or named not in gone.stderr:
        raise Mismatch("a design-spec README with no `## %s` exits %d under `--guard-only` and does not name it"
                       % (HELD_SECTION, gone.returncode))

    # The page's denominator: a design-spec summary that no longer links its
    # README fails the job, rather than leaving the summary held against nothing.
    unlinked = os.path.join(scratch, "unlinked")
    copy_in(unlinked)
    path = os.path.join(unlinked, EVALUATION)
    link = "(https://github.com/headwater-ai/headwater/blob/main/" + DESIGN_SPEC_README
    text = open(path, encoding="utf-8").read()
    if link not in text:
        raise Mismatch("%s does not link %s, so the unlinked leg has nothing to remove" % (EVALUATION, DESIGN_SPEC_README))
    open(path, "w", encoding="utf-8").write(text.replace(link, "(../taxonomies/design-spec/doctrine.md"))
    cut = guard(unlinked)
    named = ["%s: no `%s` block links %s" % (EVALUATION, SUMMARY, DESIGN_SPEC_README),
             "a `%s` block links no fixture README" % SUMMARY]
    if cut.returncode != 1 or any(n not in cut.stderr for n in named):
        raise Mismatch("an evaluation whose design-spec summary links no README exits %d under `--guard-only` and does not say so"
                       % cut.returncode)

    # The count's denominator: a row this job holds that leaves the table fails
    # the job naming the row, rather than leaving one figure fewer held.
    rowless = os.path.join(scratch, "rowless")
    copy_in(rowless)
    path = os.path.join(rowless, EVALUATION)
    kept = [l for l in open(path, encoding="utf-8").read().splitlines()
            if not any(re.match(p, l) for _, p in count[:3])]
    open(path, "w", encoding="utf-8").write("\n".join(kept) + "\n")
    bare = guard(rowless)
    named = ["%s: `## %s` lacks the `%s` row" % (EVALUATION, COUNT_SECTION, name) for name, _ in count[:3]]
    if bare.returncode != 1 or any(n not in bare.stderr for n in named):
        raise Mismatch("an evaluation without the three held rows of `## %s` exits %d under `--guard-only`; unnamed: %r"
                       % (COUNT_SECTION, bare.returncode, [n for n in named if n not in bare.stderr]))

    # The table's sum: a tool row that claims a catch, with nothing else moved,
    # leaves the rows not adding up, and must fail the job naming that row.
    text = open(os.path.join(root, EVALUATION), encoding="utf-8").read()
    original = text.splitlines()
    tools = [(n - 1, m) for _, _, h2, body in headed_blocks(text) if h2 == COUNT_SECTION
             for n, l in body for m in [re.match(r"^(\| Already caught by `(\w+)` \| )(\d+)( \|.*)$", l)] if m]
    if len(tools) != 2:
        raise Mismatch("%s carries %d `Already caught by` rows to provoke, and this arm provokes two" % (EVALUATION, len(tools)))
    for k, (i, m) in enumerate(tools):
        caught_root = os.path.join(scratch, "caught-%d" % k)
        copy_in(caught_root)
        lines = list(original)
        value = int(m.group(3)) + 2 + k
        lines[i] = "%s%d%s" % (m.group(1), value, m.group(4))
        open(os.path.join(caught_root, EVALUATION), "w", encoding="utf-8").write("\n".join(lines) + "\n")
        sums = guard(caught_root)
        named = "%s:%d: states %d already caught by `%s`, and the rows do not add up" % (EVALUATION, i + 1, value, m.group(2))
        if sums.returncode != 1 or named not in sums.stderr:
            raise Mismatch("an evaluation whose `%s` row claims %d catches exits %d under `--guard-only` and does not name it"
                           % (m.group(2), value, sums.returncode))


def report(problems, corpora, green):
    if problems:
        print("n8n fixtures: %d claims of %d corpora do not hold" % (len(problems), len(corpora)), file=sys.stderr)
        for p in problems:
            print("  " + p, file=sys.stderr)
        return 1
    print(green)
    return 0


def bless_files(root, corpora, binary, scratch):
    """Write each README from its run, then the evaluation from the READMEs, and return (problems, measured by corpus).

    A file whose write is refused is left as it is, and the refusal is a
    problem the run reports. Each figure a write changes is printed on
    standard output as `old -> new`, under the file it was written to.
    """
    problems, measured_by = [], {}
    for name, readme_path in corpora:
        rel = os.path.relpath(readme_path, root)
        try:
            text = open(readme_path, encoding="utf-8").read()
            measured = measured_figures(*run_recipe(root, readme_path, binary, os.path.join(scratch, name)))
            measured_by[name] = measured
            written, changed = write_figures(rel, text, measured)
        except Mismatch as e:
            problems.append(str(e) if str(e).startswith(rel) else "%s: %s" % (rel, e))
            continue
        if changed:
            open(readme_path, "w", encoding="utf-8").write(written)
            print("n8n fixtures: wrote %s" % rel)
            for label, old, new in changed:
                print("  %s %s -> %s" % (label, old, new))
    path = os.path.join(root, EVALUATION)
    try:
        readmes = {os.path.relpath(p, root): stated_figures(open(p, encoding="utf-8").read()) for _, p in corpora}
        written, changed = write_evaluation(open(path, encoding="utf-8").read(), readmes)
    except (Mismatch, OSError) as e:
        problems.append(str(e) if str(e).startswith(EVALUATION) else "%s: %s" % (EVALUATION, e))
        return problems, measured_by
    if changed:
        open(path, "w", encoding="utf-8").write(written)
        print("n8n fixtures: wrote %s" % EVALUATION)
        for label, old, new in changed:
            print("  line %s %s -> %s" % (label, old, new))
    return problems, measured_by


def provoke_bless_files(root, corpora, binary, measured_by, scratch):
    """Arm 6, end to end. A bless over a copy of this tree with planted figures must write the bytes the two writes give, and say so.

    The copy takes `check instances` one more in the design-spec README and a
    wrong design-spec `findings` on the evaluation. This driver then runs over
    the copy as a process, with `HEADWATER_BLESS` set and `CI` unset, so the
    environment variable, the bless branch and the hold after the write are
    all under test. It must exit 0, each file must be byte-equal to
    `write_figures` over the page as it stands here and the evaluation to
    `write_evaluation` over the READMEs so written, and its standard output
    must name each file with each figure as `old -> new`. `HW_N8N_ARMS=0`
    keeps the arms out of that run, so this arm does not run inside itself.
    """
    tree = os.path.join(scratch, "tree")
    shutil.copytree(root, tree, symlinks=True,
                    ignore=shutil.ignore_patterns(".git", "target", "node_modules"))
    want, readmes = {}, {}
    for name, readme_path in corpora:
        rel = os.path.relpath(readme_path, root)
        want[rel] = write_figures(rel, open(readme_path, encoding="utf-8").read(), measured_by[name])[0]
        readmes[rel] = stated_figures(want[rel])
    want[EVALUATION] = write_evaluation(open(os.path.join(root, EVALUATION), encoding="utf-8").read(), readmes)[0]

    design = os.path.join(tree, DESIGN_SPEC_README)
    wrong = str(int(measured_by["design-spec"]["check instances"]) + 1)
    open(design, "w", encoding="utf-8").write(
        plant(DESIGN_SPEC_README, want[DESIGN_SPEC_README], "check instances", wrong))
    page = os.path.join(tree, EVALUATION)
    text = want[EVALUATION]
    summary = re.compile(r"^(\*\*\d+ files under the corpus root, .*?\b)(\d+)( findings\b)", re.M)
    m = summary.search(text)
    if m is None:
        raise Mismatch("%s has no summary line with a `findings` figure to plant a wrong value in" % EVALUATION)
    stale = str(int(m.group(2)) + 5)
    open(page, "w", encoding="utf-8").write(text[:m.start(2)] + stale + text[m.end(2):])

    env = dict(os.environ, HEADWATER_BLESS="1", HEADWATER_BIN=binary, HW_N8N_ARMS="0")
    env.pop("CI", None)
    run = subprocess.run([sys.executable, os.path.abspath(__file__), tree], capture_output=True, text=True, env=env)
    if run.returncode != 0:
        raise Mismatch("a bless over a copy with planted figures exits %d: %s" % (run.returncode, run.stderr.strip()))
    for rel, text in sorted(want.items()):
        if open(os.path.join(tree, rel), encoding="utf-8").read() != text:
            raise Mismatch("a bless over a copy with planted figures left %s other than the write gives" % rel)
    said = run.stdout
    for line in ("n8n fixtures: wrote %s" % DESIGN_SPEC_README, "check instances %s -> %s" % (wrong, measured_by["design-spec"]["check instances"]),
                 "n8n fixtures: wrote %s" % EVALUATION, "findings %s -> %s" % (stale, m.group(2))):
        if line not in said:
            raise Mismatch("a bless over a copy with planted figures did not print `%s`; it printed %r" % (line, said))


def main(root, binary, bless=False, arms=True):
    """Check every README against the engine, or with `binary` None check only what needs no engine.

    With `bless` it first writes the held figures from the run, and then checks
    the written files with every arm, reusing each corpus's run. With `arms`
    false it runs the holds and no arm, which is how arm 6 runs it end to end.
    """
    corpora = sorted(
        (os.path.basename(os.path.dirname(os.path.dirname(os.path.dirname(p)))), p)
        for p in __import__("glob").glob(os.path.join(root, "docs/taxonomies/*/fixtures/n8n/README.md")))

    # The denominator. A suite that reports green over an input set it never
    # found is the defect HW-OBL-0147 records against the skills suite, and it
    # is the one failure mode a passing run cannot show you.
    if len(corpora) != 3:
        print("n8n fixtures: found %d corpora under docs/taxonomies/*/fixtures/n8n/, and this suite holds 3" % len(corpora), file=sys.stderr)
        for name, path in corpora:
            print("  %s" % path, file=sys.stderr)
        return 1

    problems, held, measured_by = [], 0, {}
    if bless and binary is not None:
        scratch = tempfile.mkdtemp(prefix="hw-n8n-bless-")
        try:
            problems, measured_by = bless_files(root, corpora, binary, scratch)
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    for name, readme_path in corpora:
        rel = os.path.relpath(readme_path, root)
        unheld = unheld_problems(rel, open(readme_path, encoding="utf-8").read())
        problems += unheld
        print("n8n fixtures: %s, %d check-instance counts outside `## %s`" % (rel, len(unheld), HELD_SECTION))
    # The evaluation's own denominator: a page this guard cannot find fails the
    # job, rather than leaving it green over a page it never read.
    try:
        evaluation = open(os.path.join(root, EVALUATION), encoding="utf-8").read()
    except OSError as e:
        problems.append("%s: this job holds this page and cannot read it: %s" % (EVALUATION, e))
    else:
        unheld = unheld_problems(EVALUATION, evaluation, None)
        problems += unheld
        print("n8n fixtures: %s, %d check-instance counts on a page with no held section" % (EVALUATION, len(unheld)))
        differ, figures_held = evaluation_figure_problems(root, evaluation)
        problems += differ
        print("n8n fixtures: %s, %d figures held against the README each restates" % (EVALUATION, figures_held))
    if binary is None:
        return report(problems, corpora, "n8n fixtures: no check-instance count outside `## %s` on %d pages, and none on %s"
                      % (HELD_SECTION, len(corpora), EVALUATION))

    def arm(name, done, provoke, *args):
        if not arms:
            return
        try:
            provoke(*args)
            print("n8n fixtures: " + done)
        except Mismatch as e:
            problems.append("the %s arm: %s" % (name, e))

    scratch = tempfile.mkdtemp(prefix="hw-n8n-")
    try:
        arm("unheld-count", "counts added outside `## %s` or to %s fail this job, and one inside it does not" % (HELD_SECTION, EVALUATION),
            provoke_unheld, root, corpora, os.path.join(scratch, "unheld"))
        arm("evaluation-figure", "a design-spec figure on %s that differs from its README fails this job" % EVALUATION,
            provoke_evaluation_figures, root, corpora, os.path.join(scratch, "figures"))
        for name, readme_path in corpora:
            rel = os.path.relpath(readme_path, root)
            try:
                stated = stated_figures(open(readme_path, encoding="utf-8").read())
                measured = measured_by.get(name) or measured_figures(
                    *run_recipe(root, readme_path, binary, os.path.join(scratch, name)))
                measured_by[name] = measured
                problems += compare(name, rel, stated, measured)
                if arms:
                    provoke_figure(name, rel, stated, measured)
                held += len(FIGURES)
            except Mismatch as e:
                problems.append("%s: %s" % (rel, e))
                continue
            print("n8n fixtures: %s, %d figures held" % (rel, len(FIGURES)))
            arm("bless", "%s, a bless corrects each planted figure, changes no other byte, and refuses a sentence it would have to rewrite" % rel,
                provoke_bless, name, rel, open(readme_path, encoding="utf-8").read(), measured)
        try:
            readmes = {os.path.relpath(p, root): stated_figures(open(p, encoding="utf-8").read()) for _, p in corpora}
        except Mismatch as e:
            readmes = None
            problems.append("the bless arm: %s" % e)
        if readmes is not None:
            arm("bless", "on %s, a bless corrects each planted figure, changes no other byte, refuses a row that no longer adds up, and exits 2 under CI" % EVALUATION,
                provoke_bless_evaluation, open(os.path.join(root, EVALUATION), encoding="utf-8").read(), readmes)
        if len(measured_by) == len(corpora):
            arm("bless", "a bless over a copy with planted figures writes what the writes give and prints each change",
                provoke_bless_files, root, corpora, binary, measured_by, os.path.join(scratch, "bless"))
        arm("version-pin", "a wrong version pin fails this job",
            provoke_pin, root, corpora[0][1], binary, os.path.join(scratch, "provoke"))
    finally:
        shutil.rmtree(scratch, ignore_errors=True)

    return report(problems, corpora, "n8n fixtures: %d figures of %d corpora hold, and each was read out of the page that states it"
                  % (held, len(corpora)))


if __name__ == "__main__":
    if sys.argv[2:] == ["--guard-only"]:
        sys.exit(main(sys.argv[1], None))
    # Set at all, as the engine's own recorded fixtures read it.
    bless = "HEADWATER_BLESS" in os.environ
    if bless and os.environ.get("CI", "") not in ("", "0", "false"):
        print("n8n fixtures: HEADWATER_BLESS is refused under CI, because a bless there writes into the runner's tree and then passes, "
              "which hides the mismatch this job exists to catch. Run `%s` in a checkout and commit what it writes." % BLESS, file=sys.stderr)
        sys.exit(2)
    # Off only inside arm 6, which runs this driver end to end over a copy.
    arms = os.environ.get("HW_N8N_ARMS") != "0"
    sys.exit(main(sys.argv[1], os.environ["HEADWATER_BIN"], bless, arms))
