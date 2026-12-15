#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
#
# Read the JSON body of `GET /repos/headwater-ai/headwater/releases` from
# standard input, and print the tag with the highest version in the engine's
# own release stream that carries both the archive and its checksum. The list
# order has no effect on the answer (#1756): the endpoint lists by publish
# date, so a patch release of an older line can sit above a newer line. The
# tag of a pre-release, such as `v0.6.0-rc1`, and a tag with build metadata are
# never the answer, not even for a range that names one: a person installs an
# engine pre-release by naming its tag (HW-DR-0157). Print nothing, and exit
# 0, when no tag qualifies: the caller (`resolve-version.sh`) decides that a
# "latest" no release answers is a refusal, and this script's job is finding,
# not judging.
#
# With `--range RANGE`, the tag must also satisfy the engine range a corpus
# states in the `engine:` line of `.headwater/taxonomy.yml` (#1600), so a
# corpus that pins an older line gets the highest release of that line and
# not the newest release.
# A range this syntax cannot read exits 2 with the reason on standard error,
# before any release is looked at.
#
# Two more modes, for the caller and for the fixtures:
#
#     resolve-latest.py --engine-line FILE      print the range FILE states, or nothing
#     resolve-latest.py --satisfies RANGE VER   print yes, no or error
#
# The range syntax is the engine's own, and `release::satisfies` in
# `engine/crates/resolve/src/release.rs` is its definition. `satisfies` below
# is a second reading of it, written so that no engine has to exist before
# one is chosen. `engine/crates/resolve/tests/engine-ranges.tsv` is the case
# table both readings answer to, and `tools/repo/integrations-fixtures.sh`
# holds this one to it row by row.
#
# Pulled out of `resolve-version.sh` as its own file so that
# `tools/repo/integrations-fixtures.sh` can hold this logic against the
# shapes a real release list actually carries, with no network reachable and
# no corpus needed: an engine release with the asset, a `taxonomy/…` release
# (a different stream, never a match), and an engine release with no asset at
# all — `v0.1.1`, a real, not hypothetical, collision with an immutable
# release object that this repository's own release history carries.
import json
import re
import sys

U64_MAX = 2**64 - 1
OPERATORS = (">=", "<=", ">", "<", "=")
# The characters Rust's `split_whitespace` and `trim` read as blank: Unicode
# White_Space. Python's own `split()` and `strip()` also take U+001C to
# U+001F, which the engine does not, so neither is used here.
BLANKS = "\t\n\x0b\x0c\r \x85\xa0                　"


def terms_of(range_):
    return [term for term in re.split(f"[{BLANKS}]+", range_) if term]


def numbers(version):
    """One to three dot-separated whole numbers; an absent part is zero."""
    split = version.split(".")
    if len(split) > 3:
        raise ValueError(f"`{version}` has more than three parts")
    parts = [0, 0, 0]
    for index, part in enumerate(split):
        # Rust's u64 parse: an optional `+`, then ASCII digits, below 2^64.
        # Leading zeros go first, so a long run of them is no large number.
        if not re.fullmatch(r"\+?[0-9]+", part):
            raise ValueError(f"`{version}` is not three numbers")
        digits = part.lstrip("+").lstrip("0") or "0"
        if len(digits) > 20 or int(digits) > U64_MAX:
            raise ValueError(f"`{version}` holds a number past 2^64")
        parts[index] = int(digits)
    return tuple(parts)


# SemVer 2.0.0 in full: three numbers, a pre-release, then build metadata.
NUMBER = r"(?:0|[1-9][0-9]*)"
SEMVER = re.compile(
    rf"({NUMBER}\.{NUMBER}\.{NUMBER})"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)


def identifier(text):
    """The sort key of one pre-release identifier.

    Digits alone compare as a number of any size, so the length goes before
    the text, and they sort below every other identifier."""
    if re.fullmatch(r"[0-9]+", text):
        if len(text) > 1 and text.startswith("0"):
            raise ValueError(f"the number `{text}` has a leading zero")
        return (0, len(text), text)
    return (1, 0, text)


def parse(version):
    """The sort key of a version: its three numbers, then its pre-release.

    The plain form is read first, and the SemVer form only where the plain one
    does not read. A release sorts above every pre-release of its numbers. The
    build metadata is read and dropped, because no comparison reads it."""
    trimmed = version.strip(BLANKS)
    if not trimmed:
        raise ValueError("a version with no digits in it")
    try:
        return numbers(trimmed), (1, ())
    except ValueError:
        match = SEMVER.fullmatch(trimmed)
        if not match:
            raise
    core = numbers(match.group(1))
    if match.group(2) is None:
        return core, (1, ())
    return core, (0, tuple(identifier(part) for part in match.group(2).split(".")))


def is_pre_release(key):
    return key[1][0] == 0


def split_operator(term):
    for operator in OPERATORS:
        if term.startswith(operator):
            return operator, term[len(operator):]
    return "=", term


def satisfies(range_, version):
    """True or False, or ValueError, as `release::satisfies` answers."""
    target = parse(version)
    comparators = 0
    # A pre-release satisfies a range only when some comparator carries a
    # pre-release of the same three numbers.
    named = not is_pre_release(target)
    for term in terms_of(range_):
        comparators += 1
        operator, rest = split_operator(term)
        bound = parse(rest)
        held = {
            ">=": target >= bound,
            ">": target > bound,
            "<=": target <= bound,
            "<": target < bound,
            "=": target == bound,
        }[operator]
        if not held:
            return False
        named = named or (is_pre_release(bound) and bound[0] == target[0])
    if comparators == 0:
        raise ValueError("it states no comparison at all")
    return named


def check_range(range_):
    """Refuse a range any of whose comparators cannot be read."""
    terms = terms_of(range_)
    if not terms:
        raise ValueError("it states no comparison at all")
    for term in terms:
        parse(split_operator(term)[1])


def engine_line(path):
    """The range in the first top-level `engine:` line of a taxonomy file."""
    # `utf-8-sig` drops one byte order mark at the start of the file, as the
    # engine's loader does, so a range on line 1 behind one is read (#1755).
    try:
        with open(path, encoding="utf-8-sig") as handle:
            lines = handle.read().splitlines()
    except OSError:
        return ""
    for line in lines:
        match = re.match(r"engine:[ \t]*(.*)$", line)
        if not match:
            continue
        value = match.group(1)
        quoted = re.match(r"\"([^\"]*)\"|'([^']*)'", value)
        if quoted:
            return (quoted.group(1) if quoted.group(1) is not None else quoted.group(2)).strip()
        return re.sub(r"[ \t]+#.*$", "", value).strip()
    return ""


def resolve_latest(releases, range_=None):
    """The highest-versioned engine tag that qualifies, whatever the list order."""
    candidates = []
    for release in releases:
        tag = release.get("tag_name", "")
        # The engine stream alone: "v<digit>...", never "taxonomy/...".
        if "/" in tag or not tag.startswith("v"):
            continue
        if len(tag) < 2 or not tag[1].isdigit():
            continue
        # A pre-release or a build, by its form and before any range is read.
        if "-" in tag or "+" in tag:
            continue
        try:
            version = parse(tag[1:])
            if range_ is not None and not satisfies(range_, tag[1:]):
                continue
        except ValueError:
            # A tag that is no version is never an answer, with a range or
            # without one.
            continue
        names = {asset.get("name", "") for asset in release.get("assets", [])}
        want = f"headwater-{tag}-x86_64-unknown-linux-gnu.tar.gz"
        if want in names and f"{want}.sha256" in names:
            candidates.append((version, tag))
    if not candidates:
        return None
    return max(candidates, key=lambda candidate: candidate[0])[1]


def main(argv):
    if len(argv) == 3 and argv[1] == "--engine-line":
        value = engine_line(argv[2])
        if value:
            print(value)
        return 0
    if len(argv) == 4 and argv[1] == "--satisfies":
        try:
            print("yes" if satisfies(argv[2], argv[3]) else "no")
        except ValueError:
            print("error")
        return 0
    range_ = None
    if len(argv) == 3 and argv[1] == "--range":
        range_ = argv[2]
        try:
            check_range(range_)
        except ValueError as reason:
            print(f'the engine range "{range_}" cannot be read: {reason}', file=sys.stderr)
            return 2
    elif len(argv) != 1:
        print("usage: resolve-latest.py [--range RANGE] < releases.json", file=sys.stderr)
        return 2
    tag = resolve_latest(json.load(sys.stdin), range_)
    if tag:
        print(tag)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
