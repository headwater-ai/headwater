"""List the specification sentences that close a set with a count, and compare them with the ledger that records each one's verdict.

    python3 -I tools/measure/spec-count-sentences.py [--root <dir>]
    python3 -I tools/measure/spec-count-sentences.py --compare tools/measure/spec-count-sentences.tsv [--part <file>]...

A sentence such as "the four formats" goes false when the set it counts grows,
and no rule reads a count in prose against its source (HW-OBL-0143, #1521).
This instrument derives the population of such sentences with the filter that
HW-OBL-0143 states, so that the population can be derived again on a later
date and compared:

- The unit is one sentence of running prose in `docs/spec/*.md`. Front matter,
  fenced code and table rows are skipped.
- A sentence ends at `.`, `?` or `!` followed by a space.
- Filter 1: the sentence holds a number word from `two` to `twelve`, or `both`,
  or `either`.
- Filter 2: such a word directly follows `the`, `these`, `those`, `its`,
  `their`, `all`, `they` or `it`.
- Filter 3: the sentence names one of the enumerable nouns below, in the
  singular or the plural.

The filter has three blind spots, and HW-OBL-0143 records each one. It skips
every table row, and it misses a list that closes a set with no number word.
Its noun list is the one
HW-OBL-0143 names, and that list has no `file`, so a sentence such as "the
three files" is never a candidate. A count written in digits, such as "the 3
rules", is never a candidate either.

With no `--compare`, it prints the three nested counts, one line each, and then
each candidate as `<part><TAB><sentence>`.

With `--compare <ledger>`, it reads the ledger, one row for each candidate:
`<part><TAB><sentence><TAB><verdict><TAB><source>`, with one header row. A row
is keyed on its sentence text and never on a line number. A `fixed` row holds
the sentence as rewritten, and a rewrite that removed the count leaves the
population, so such a row needs its sentence only to stand in the part as
running prose. It prints one line
for each discrepancy and exits 1 if there is one:

    missing<TAB><part><TAB><sentence>     a candidate that no row holds
    gone<TAB><part><TAB><sentence>        a row that no candidate matches
    unchecked<TAB><part><TAB><sentence>   a row whose verdict is `unchecked`

`--part <file>` limits the comparison to the named parts, on both sides. A part
is named by its file name, with or without `docs/spec/`.

It exits 2 on a usage error or a malformed ledger: a verdict outside the six
below, a row with no source when its verdict is not `unchecked`, or a row with
the wrong number of fields. No hook and no CI job runs it, because the ledger
is a measurement record and not a gate. `tools/measure/spec-count-sentences-fixtures.sh`
holds it to the filter and to the comparison.
"""

import argparse
import os
import re
import sys

NUMBER = r"(?:two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|both|either)"
DETERMINER = r"(?:the|these|those|its|their|all|they|it)"

# The enumerable nouns HW-OBL-0143 names, each with its plural.
NOUNS = {
    "exit": "exits",
    "exit status": "exit statuses",
    "verb": "verbs",
    "crate": "crates",
    "rule": "rules",
    "kind": "kinds",
    "facet": "facets",
    "relation": "relations",
    "shelf": "shelves",
    "format": "formats",
    "stream": "streams",
    "severity": "severities",
    "scope": "scopes",
    "emitter": "emitters",
    "arm": "arms",
    "barrier": "barriers",
    "tier": "tiers",
    "key": "keys",
}

VERDICTS = {
    "holds": "the count matches the source the row names",
    "fixed": "the count was wrong and the sentence is rewritten",
    "anaphora": "the number refers back to items the same or the previous sentence names",
    "dated": "a statement about a past run or date, true at that date",
    "generated": "a line of a generated file; the record it reprints is checked",
    "unchecked": "not yet checked against its source",
}

HAS_NUMBER = re.compile(r"\b" + NUMBER + r"\b", re.IGNORECASE)
AFTER_DETERMINER = re.compile(r"\b" + DETERMINER + r"\s+" + NUMBER + r"\b", re.IGNORECASE)
_forms = [form for pair in NOUNS.items() for form in pair]
HAS_NOUN = re.compile(
    r"\b(?:" + "|".join(re.escape(f) for f in sorted(_forms, key=len, reverse=True)) + r")\b",
    re.IGNORECASE,
)
SENTENCE_END = re.compile(r"(?<=[.?!])\s+")


def prose_lines(text):
    """Yield the lines of running prose: no front matter, fence or table row."""
    lines = text.split("\n")
    start = 0
    if lines and lines[0].strip() == "---":
        for i in range(1, len(lines)):
            if lines[i].strip() == "---":
                start = i + 1
                break
    fence = False
    for line in lines[start:]:
        stripped = line.strip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            fence = not fence
            continue
        if fence or stripped.startswith("|"):
            continue
        yield line


def derive(root):
    """Return the three nested counts, the candidates as (part, sentence), and
    every sentence of running prose as (part, sentence)."""
    spec = os.path.join(root, "docs", "spec")
    counts = [0, 0, 0]
    candidates = []
    prose = set()
    for name in sorted(os.listdir(spec)):
        if not name.endswith(".md"):
            continue
        with open(os.path.join(spec, name), encoding="utf-8") as handle:
            text = handle.read()
        for line in prose_lines(text):
            for sentence in SENTENCE_END.split(line):
                sentence = sentence.strip()
                prose.add((name, sentence))
                if not HAS_NUMBER.search(sentence):
                    continue
                counts[0] += 1
                if not AFTER_DETERMINER.search(sentence):
                    continue
                counts[1] += 1
                if not HAS_NOUN.search(sentence):
                    continue
                counts[2] += 1
                candidates.append((name, sentence))
    return counts, candidates, prose


def read_ledger(path):
    """Return the rows as (part, sentence, verdict), or exit 2 on a malformed row."""
    rows = []
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().split("\n")
    for number, line in enumerate(lines[1:], 2):
        if not line:
            continue
        fields = line.split("\t")
        if len(fields) != 4:
            refuse(f"{path}:{number}: {len(fields)} fields, expected 4")
        part, sentence, verdict, source = fields
        if verdict not in VERDICTS:
            refuse(f"{path}:{number}: verdict `{verdict}` is not one of {', '.join(VERDICTS)}")
        if verdict != "unchecked" and not source.strip():
            refuse(f"{path}:{number}: verdict `{verdict}` names no source")
        rows.append((part, sentence, verdict))
    return rows


def refuse(message):
    print(f"spec-count-sentences: {message}", file=sys.stderr)
    sys.exit(2)


def main():
    parser = argparse.ArgumentParser(add_help=True)
    default_root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    parser.add_argument("--root", default=default_root)
    parser.add_argument("--compare", metavar="LEDGER")
    parser.add_argument("--part", action="append", default=[])
    args = parser.parse_args()
    if args.part and not args.compare:
        refuse("--part limits --compare, and there is no --compare")

    counts, candidates, prose = derive(args.root)
    if not args.compare:
        print(f"sentences with a number word: {counts[0]}")
        print(f"following a determiner: {counts[1]}")
        print(f"naming an enumerable noun: {counts[2]}")
        for part, sentence in candidates:
            print(f"{part}\t{sentence}")
        return 0

    rows = read_ledger(args.compare)
    parts = {os.path.basename(p) for p in args.part}

    def wanted(part):
        return not parts or part in parts

    found = {(p, s) for p, s in candidates if wanted(p)}
    held = {(p, s) for p, s, _ in rows if wanted(p)}
    report = []
    for part, sentence in candidates:
        if (part, sentence) in found and (part, sentence) not in held:
            report.append(("missing", part, sentence))
    for part, sentence, verdict in rows:
        if not wanted(part):
            continue
        if (part, sentence) not in found:
            # A `fixed` rewrite may have removed the count, so its sentence
            # need only stand in the part as running prose.
            if verdict == "fixed" and (part, sentence) in prose:
                continue
            report.append(("gone", part, sentence))
        elif verdict == "unchecked":
            report.append(("unchecked", part, sentence))
    seen = set()
    for line in report:
        if line not in seen:
            seen.add(line)
            print("\t".join(line))
    return 1 if report else 0


if __name__ == "__main__":
    sys.exit(main())
