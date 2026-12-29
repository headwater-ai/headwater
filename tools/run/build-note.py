"""The program of `tools/run/build-note.sh`, whose header states the interface,
the formats and every refusal. Run it through that script."""

import json
import os
import re
import subprocess
import sys

HAND = ["What was built", "Decisive fixture", "Numbers that moved", "Evidence", "Not checked", "Changelog"]
UPKEEP = "## Upkeep (headwater-maintainer)"
NO_AGENT = "UPKEEP: not run, no Agent tool"
STEPS = ["pre-pr", "clippy", "mutants"]
REPO = "headwater-ai/headwater"

FENCE = re.compile(r"^[ \t]*(`{3,}|~{3,})(.*)$")
PARTS = "Touched|Stale|Owed|Unmeasured"
# A heading of the maintainer's report, in each spelling its reports have used:
# `### Stale`, `## 2. Stale`, `**Stale**`, `**Owed.**`, `**Stale: none.** text`.
HEADING = re.compile(rf"^ {{0,3}}#{{1,6}}[ \t]+(?:\d+[.)][ \t]+)?\**({PARTS})\b\**(?![ \t]+\w)[.:]?[ \t]*(.*)$")
BOLD = re.compile(rf"^ {{0,3}}(?:\d+[.)][ \t]+)?\*\*(?:\d+[.)][ \t]+)?({PARTS})(?:[.:][ \t]*([^*]*))?\*\*[.:]?[ \t]*(.*)$")
# `**Owed to a person:**` opens the part where nothing has, and is text of it
# where it is open already. The line is kept whole.
LOOSE = re.compile(r"^ {0,3}\*\*(Stale|Owed) (?:to|by|from|in|for)\b")
SAME_LINE = re.compile(rf"[ \t]+(?=\*\*(?:{PARTS})(?:[.:][^*]*)?\*\*)")

KEYWORD = re.compile(
    r"(?<![^\W_])(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)[\s:*_`\[<]+"
    r"(?:https?://github\.com/([\w.-]+/[\w.-]+)/(?:issues|pull)/|([\w.-]+/[\w.-]+)#|#|GH-)(\d+)",
    re.I,
)
# The reader of `tools/repo/release.py`, `changelog_texts`, copied so that a
# body is read back here as the release reads it.
CHANGELOG = re.compile(r"^## Changelog[ \t]*\n(.*?)(?=^## |\Z)", re.M | re.S)
SIGNATURE = re.compile(r"^(?:🤖|https://claude\.ai/)", re.M)


class Refused(Exception):
    """Each argument is one cause, and each cause is one line."""


def usage(why):
    print(f"build-note: {why}", file=sys.stderr)
    sys.exit(2)


def read(path):
    with open(path, encoding="utf-8", errors="surrogateescape", newline="") as f:
        return f.read()


def read_text(path):
    return read(path).replace("\r\n", "\n")


def write_all(files):
    """Write every file under a temporary name first, so that a failed write
    replaces nothing."""
    made = []
    try:
        for path, text in files:
            tmp = f"{path}.{os.getpid()}.tmp"
            made.append((tmp, path))
            with open(tmp, "w", encoding="utf-8", errors="surrogateescape", newline="") as f:
                f.write(text)
        for tmp, path in made:
            os.replace(tmp, path)
    finally:
        for tmp, _ in made:
            if os.path.exists(tmp):
                os.unlink(tmp)


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, errors="surrogateescape")


def unfenced(text):
    """Yield (line, outside) for each line, `outside` false for a line of a
    fenced block. The last value is (None, open), true when a fence is open."""
    fence = ""
    for line in text.split("\n"):
        m = FENCE.match(line)
        if fence:
            if m and m[1][0] == fence[0] and len(m[1]) >= len(fence) and not m[2].strip():
                fence = ""
            yield line, False
        elif m and not (m[1][0] == "`" and "`" in m[2]):
            fence = m[1]
            yield line, False
        else:
            yield line, True
    yield None, bool(fence)


def hides(text):
    """Why `text` would hide what follows it on GitHub, or None."""
    shown = []
    for line, outside in unfenced(text):
        if line is None:
            if outside:
                return "opens a fence that never closes"
        elif outside:
            shown.append(re.sub(r"(`+)(?!`).*?(?<!`)\1(?!`)", "", line))
    shown = "\n".join(shown)
    if shown.rfind("<!--") > shown.rfind("-->"):
        return "opens an HTML comment that never closes"
    return None


# --- the hand-written files ----------------------------------------------------


def read_hand(scratch):
    path = os.path.join(scratch, "hand.md")
    if not os.path.isfile(path):
        raise Refused(f"no hand.md in {scratch}: write the title and the sections {', '.join(HAND)}.")
    title, name, found, causes = None, None, {}, []
    text = read_text(path)
    why = hides(text)
    if why:
        raise Refused(f"hand.md {why}.")
    for line, outside in unfenced(text):
        if line is None:
            break
        if outside and title is None:
            if not line.strip():
                continue
            if not re.match(r"# \S", line):
                raise Refused("hand.md does not open with its title, `# <title>`.")
            title = line[2:].strip()
        elif outside and re.match(r"##[ \t]", line):
            name = line[2:].strip()
            if name not in HAND:
                causes.append(f"hand.md has a section `{name}`, which no part of the note takes. Use ### inside a section.")
            elif name in found:
                causes.append(f"hand.md has the section `{name}` twice.")
            found[name] = []
        elif name is None:
            if line.strip():
                causes.append(f"hand.md has text before its first section: {line.strip()}")
        else:
            found[name].append(line)
    if title is None:
        raise Refused("hand.md is empty.")
    if re.match(r"(closes|refs)\b", title, re.I):
        causes.append(f"the title in hand.md opens `{title.split()[0]}`: leave that word out, because the evidence decides it.")
    hand = {k: "\n".join(v).strip("\n") for k, v in found.items()}
    for want in HAND:
        if not hand.get(want, "").strip():
            causes.append(f"hand.md has {'an empty' if want in hand else 'no'} section `{want}`.")
    if causes:
        raise Refused(*causes)
    return title, hand


def rows_of(path):
    if not os.path.isfile(path):
        return []
    return [line.split("\t") for line in read_text(path).split("\n") if line.strip()]


def read_mutations(scratch):
    rows = []
    for row in rows_of(os.path.join(scratch, "mutations.tsv")):
        if len(row) not in (2, 3) or not re.fullmatch(r"\d+", row[1].strip()):
            raise Refused(f"mutations.tsv has a line that is not `<mutant>` TAB `<exit>` TAB `<red test>`: {' | '.join(row)}")
        rows.append((row[0].strip(), int(row[1]), row[2].strip() if len(row) == 3 else ""))
    return rows


def read_upkeep(scratch):
    """None where there is no file, NO_AGENT, or {"Stale": text, "Owed": text}."""
    path = os.path.join(scratch, "upkeep.md")
    if not os.path.isfile(path):
        return None
    text = read_text(path)
    parts = split_report(text)
    if not parts:
        # A builder that passed the report on has quoted all of it before.
        parts = split_report(re.sub(r"^ ?> ?", "", text, flags=re.M))
    if not parts and any(line.strip() == NO_AGENT for line in text.split("\n")):
        return NO_AGENT
    return parts


def split_report(text):
    parts, part = {}, None

    def take(line):
        nonlocal part
        m = HEADING.match(line)
        rest = m and m[2]
        if not m:
            m = BOLD.match(line)
            rest = m and " ".join(x.strip() for x in (m[2], m[3]) if x and x.strip())
        if m:
            part = m[1]
            parts.setdefault(part, []).append("")
            if rest:
                parts[part] += [rest, ""]
            return
        m = LOOSE.match(line)
        if m:
            part = m[1]
        if part:
            parts.setdefault(part, []).append(re.sub(r"^( {0,3})#{1,3}(?=[ \t])", r"\1####", line))

    for line, outside in unfenced(text):
        if line is None:
            break
        if not outside:
            if part:
                parts[part].append(line)
        elif BOLD.match(line):
            for piece in SAME_LINE.split(line):
                take(piece)
        else:
            take(line)
    return {k: "\n".join(v).strip("\n") for k, v in parts.items() if k in ("Stale", "Owed")}


def check_upkeep(upkeep):
    if upkeep is None:
        return ["there is no upkeep.md: the maintainer writes its report there, or a builder with no Agent tool "
                f"writes the line `{NO_AGENT}`."]
    if upkeep == NO_AGENT:
        return []
    causes = [f"upkeep.md has {'an empty' if k in upkeep else 'no'} {k} part." for k in ("Stale", "Owed")
              if not upkeep.get(k, "").strip()]
    return causes + [f"the {k} part of upkeep.md {hides(v)}." for k, v in upkeep.items() if hides(v)]


# --- what the gate wrote ---------------------------------------------------------


def read_gate(scratch):
    path = os.path.join(scratch, "gate-result.txt")
    if not os.path.isfile(path):
        raise Refused(f"no gate-result.txt in {scratch}: run the gate first.")
    lines = read_text(path).split("\n")
    if not re.match(r"GATE: (pass|fail at \S.*)$", lines[0]):
        raise Refused(f"line 1 of gate-result.txt is not `GATE: pass` or `GATE: fail at <step>`: {lines[0]}")
    m = re.fullmatch(r"HEAD: ([0-9a-f]{40,64})", lines[1] if len(lines) > 1 else "")
    if not m:
        raise Refused("line 2 of gate-result.txt is not `HEAD: <full sha>`.")
    gate = {"line": lines[0], "head": m[1], "runs": {}, "said": {}}
    for line in lines[2:]:
        if line.startswith("RUN: "):
            row = line[5:].split("\t")
            if len(row) != 4 or not re.fullmatch(r"-|\d+", row[1]):
                raise Refused(f"gate-result.txt has a malformed line: {line}")
            gate["runs"][row[0]] = row[1:]
        elif line.startswith("SAID: ") and "\t" in line:
            step, said = line[6:].split("\t", 1)
            gate["said"][step] = said
    lost = [s for s in STEPS if s not in gate["runs"]]
    if lost:
        raise Refused(*[f"gate-result.txt has no `RUN:` line for {s}." for s in lost])
    for step, key in (("pre-pr", "PRE-PR:"), ("mutants", "MUTANTS:")):
        code, log, _ = gate["runs"][step]
        gate[step] = []
        if code == "-":
            gate[step + " line"] = f"{key} not run, {log}"
            continue
        try:
            gate[step] = read_text(log).split("\n")
        except OSError as e:
            raise Refused(f"the log of {step} cannot be read: {log} ({e.strerror}).")
        gate[step + " line"] = next((x for x in gate[step] if x.startswith(key)), f"The log of {step} holds no `{key}` line.")
    gate["after"] = commits_after(gate["head"])
    return gate


def commits_after(sha):
    if git("merge-base", "--is-ancestor", sha, "HEAD").returncode:
        raise Refused(f"the gate ran on {sha}, which is not an ancestor of HEAD: run the gate on this branch.")
    log = git("log", "--format=%h %s", f"{sha}..HEAD")
    if log.returncode:
        raise Refused(f"git cannot list the commits after {sha}: {log.stderr.strip()}")
    return log.stdout.splitlines()


# --- the note ----------------------------------------------------------------------


def cell(text):
    return " ".join(text.split()).replace("|", "\\|")


def code(text):
    """A code span for a table cell. A `|` is escaped inside it, because a table
    is split into cells before a code span is read."""
    text = cell(text)
    ticks = "`" * (max([len(x) for x in re.findall("`+", text)], default=0) + 1)
    pad = " " if text[:1] == "`" or text[-1:] == "`" else ""
    return f"{ticks}{pad}{text}{pad}{ticks}"


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "---|" * len(head)] + ["| " + " | ".join(r) + " |" for r in rows])


def gate_section(gate):
    rows = []
    for step in STEPS:
        status, log, command = gate["runs"][step]
        said = gate["said"].get(step) or gate.get(step + " line")
        if status == "-":
            said = f"not run: {log}"
        rows.append([code(command), status, cell(said or ("pass" if status == "0" else "fail"))])
    n = len(gate["after"])
    where = f"The gate ran on {gate['head']}."
    if n:
        where += f" {n} commit{'s' if n > 1 else ''} follow{'' if n > 1 else 's'} it:\n\n" + "\n".join(f"- {c}" for c in gate["after"])
    return "\n\n".join(["## Gate", gate["line"], gate["pre-pr line"], where, table(["command", "exit", "result"], rows)])


def place_free(mutant):
    """A mutant without its line and column, which an edit above it moves."""
    return re.sub(r"^([^:\t]+):\d+(?::\d+)?(?=:)", r"\1", mutant.strip())


def red_tests(log):
    try:
        text = read_text(log)
    except OSError:
        return "its log is gone"
    names = list(dict.fromkeys(re.findall(r"^test (.+) \.\.\. FAILED$", text, re.M)))
    if not names:
        return "no test named in its log"
    more = f" and {len(names) - 3} more" if len(names) > 3 else ""
    return ", ".join(code(n) for n in names[:3]) + more


def tool_mutants(gate, scratch):
    """The rows of the run of `mutants.sh` and its count of unviable mutants."""
    line = gate["mutants line"]
    if not re.search(r"\bsurvived of \d+ tried", line):
        return [], 0
    logs = next((x[6:] for x in gate["mutants"] if x.startswith("LOGS: ")), None)
    if not logs:
        raise Refused("the log of mutants has no `LOGS:` line, so its mutants cannot be listed.")
    out = os.path.join(logs, "mutants.out")
    try:
        outcomes = json.loads(read_text(os.path.join(out, "outcomes.json")))["outcomes"]
    except (OSError, ValueError, KeyError) as e:
        raise Refused(f"the mutants cannot be read from {out}/outcomes.json ({type(e).__name__}).")
    # One line answers one survivor, so an answer is spent when it is used.
    answers = {}
    for row in rows_of(os.path.join(scratch, "survivors.tsv")):
        if len(row) > 1 and row[1].strip():
            answers.setdefault(place_free(row[0]), []).append(" ".join(row[1:]).strip())
    survived, timeouts, others, unviable = [], [], [], 0
    for o in outcomes:
        if not isinstance(o["scenario"], dict):
            continue
        name = o["scenario"]["Mutant"]["name"]
        if o["summary"] == "Unviable":
            unviable += 1
        elif o["summary"] == "MissedMutant":
            held = answers.get(place_free(name))
            survived.append([code(name), "survived", cell(held.pop(0)) if held else "no reason in survivors.tsv"])
        elif o["summary"] == "Timeout":
            timeouts.append([code(name), "timeout", "-"])
        else:
            word = "caught" if o["summary"] == "CaughtMutant" else o["summary"]
            others.append([code(name), word, red_tests(os.path.join(out, o["log_path"]))])
    return survived + timeouts + others, unviable


def mutants_section(gate, scratch):
    rows, unviable = tool_mutants(gate, scratch)
    out = ["## Mutants", gate["mutants line"]]
    if rows:
        out.append(table(["mutant", "result", "red test, or why no case holds it"], rows))
    if unviable:
        out.append(f"{unviable} more did not compile.")
    hand = read_mutations(scratch)
    if hand:
        out.append("Broken by hand:")
        out.append(table(["mutant", "result", "red test"],
                         [[code(m), f"exit {e}" if e else "survived", code(t) if t else "-"] for m, e, t in hand]))
    return "\n\n".join(out)


def follow_up(old):
    """Everything of an earlier build.md from its first `## Follow-up` heading.
    A fence that never closes hides no heading here: a later stage reads this
    part to learn whether its finding is answered, so it is never dropped."""
    starts, at = [], 0
    for line, outside in unfenced(old):
        if line is None:
            break
        if re.match(r"## Follow-up\b", line):
            starts.append((at, outside))
        at += len(line) + 1
    shown = [s for s, outside in starts if outside]
    if not shown and hides(old):
        shown = [s for s, _ in starts]
    return old[shown[0]:] if shown else ""


def compose_note(issue, scratch):
    title, hand = read_hand(scratch)
    gate = read_gate(scratch)
    upkeep = read_upkeep(scratch)
    if upkeep is None:
        kept = "There is no upkeep.md: the maintainer has not reported."
    elif upkeep == NO_AGENT:
        kept = NO_AGENT
    else:
        kept = "The **Stale** and **Owed** parts are in [pr-body.md](pr-body.md), under this heading."
    branch = git("rev-parse", "--abbrev-ref", "HEAD").stdout.strip()
    head = git("rev-parse", "HEAD").stdout.strip()
    out = [f"# {title}", f"Issue: {'none' if issue == 'none' else '#' + issue}\\\nBranch: {branch}\\\nHEAD: {head}"]
    out += [f"## {k}\n\n{hand[k]}" for k in HAND if k not in ("Evidence", "Changelog")]
    out += [gate_section(gate), mutants_section(gate, scratch), f"{UPKEEP}\n\n{kept}"]
    path = os.path.join(scratch, "build.md")
    tail = follow_up(read(path)) if os.path.isfile(path) else ""
    return "\n\n".join(out) + "\n" + ("\n" + tail if tail else "")


# --- the body ----------------------------------------------------------------------


def clauses_of(issue):
    tool = os.path.join(os.path.dirname(os.path.abspath(__file__)), "gh-issue.sh")
    ran = subprocess.run(["sh", tool, "clauses", issue], capture_output=True, text=True)
    if ran.returncode:
        said = " ".join(ran.stderr.split())
        raise Refused(f"the clauses of #{issue} cannot be read: {said or 'exit ' + str(ran.returncode)}")
    found = [line.split(" ", 1)[0] for line in ran.stdout.splitlines()]
    if not found:
        raise Refused(f"#{issue} has no clause: no checkbox under a Done-when heading, so nothing can account for it.")
    return found


def read_evidence(text):
    """{issue: {clause: (met, text)}} in the order of the section."""
    given, causes = {}, []
    for line in text.split("\n"):
        if not line.strip():
            continue
        m = re.match(r"[-*+][ \t]+#(\d+)\.(\d+)(?:[ \t]+(.*))?$", line)
        if not m:
            causes.append(f"`## Evidence` has a line that is not `- #<issue>.<k> <evidence>`: {line.strip()}")
            continue
        issue, k, said = m[1], m[2], (m[3] or "").strip()
        met = not re.match(r"open\b", said, re.I)
        if not met:
            reason = re.match(r"open:[ \t]*(\S.*)", said, re.I)
            if not reason:
                causes.append(f"#{issue}.{k} opens `open` and is not `open: <reason>`.")
                continue
            said = reason[1]
        elif not said:
            causes.append(f"#{issue}.{k} has no evidence.")
            continue
        if k in given.setdefault(issue, {}):
            causes.append(f"#{issue}.{k} has two lines in `## Evidence`.")
        given[issue][k] = (met, said)
    if causes:
        raise Refused(*causes)
    return given


def account(issue, evidence):
    """The lines of the clause list, and the word for each issue."""
    given = read_evidence(evidence)
    given = {issue: given.get(issue, {}), **{k: v for k, v in given.items() if k != issue}}
    lines, words, causes = [], {}, []
    for n, said in given.items():
        try:
            known = clauses_of(n)
        except Refused as e:
            causes += e.args
            continue
        causes += [f"#{n}.{k} has neither evidence nor `open: <reason>` in hand.md." for k in known if k not in said]
        causes += [f"#{n}.{k} is in hand.md, and #{n} has {len(known)} clauses." for k in said if k not in known]
        for k in known:
            if k in said:
                met, text = said[k]
                lines.append(f"- [x] #{n}.{k} {text}" if met else f"- [ ] #{n}.{k} open: {text}")
        words[n] = "Closes" if all(met for met, _ in said.values()) else "Refs"
    if causes:
        raise Refused(*causes)
    return lines, words


def stray_keywords(text, closed):
    causes = []
    for m in KEYWORD.finditer(text):
        where = m[1] or m[2]
        if m[3] in closed and (where is None or where.lower() == REPO):
            continue
        causes.append(f"`{' '.join(m[0].split())}` would close #{m[3]} on the merge, and this pull request does not: "
                      "GitHub reads the keyword in any sentence, a negated one too. Write \"does not complete\".")
    return list(dict.fromkeys(causes))


def compose_body(issue, scratch):
    note = compose_note(issue, scratch)
    path = os.path.join(scratch, "build.md")
    causes = []
    if not os.path.isfile(path):
        causes.append(f"there is no build.md in {scratch}: run `note` first.")
    elif read(path) != note:
        causes.append("build.md is not what `note` writes now, so the body would not agree with it: run `note` again.")
    title, hand = read_hand(scratch)
    gate = read_gate(scratch)
    upkeep = read_upkeep(scratch)
    if gate["line"] != "GATE: pass":
        causes.append(f"the gate did not pass: {gate['line']}")
    if not re.match(r"PRE-PR: ok\b", gate["pre-pr"][0] if gate["pre-pr"] else ""):
        causes.append(f"the log of pre-pr does not open `PRE-PR: ok`: {gate['pre-pr line']}")
    causes += check_upkeep(upkeep)
    lines, words = [], {}
    if issue != "none":
        try:
            lines, words = account(issue, hand["Evidence"])
        except Refused as e:
            causes += e.args

    n = len(gate["after"])
    ran = f"Gate on {gate['head']}{f' ({n} later commits)' if n else ''}: `{gate['pre-pr line']}`, `{gate['mutants line']}`"
    if isinstance(upkeep, dict):
        kept = "\n\n".join(f"### {k}\n\n{upkeep.get(k, '')}" for k in ("Stale", "Owed"))
    else:
        kept = NO_AGENT
    out = ["\n".join(f"{word} #{k}" for k, word in words.items())] if words else []
    out.append(hand["What was built"])
    out.append("## Done when\n\n" + "\n".join(lines) if issue != "none" else "## Evidence\n\n" + hand["Evidence"])
    out += [ran, f"## Changelog\n\n{hand['Changelog']}", f"{UPKEEP}\n\n{kept}"]
    trailer = os.path.join(scratch, "trailer.md")
    if os.path.isfile(trailer):
        out.append(read_text(trailer).strip("\n"))
    body = "\n\n".join(out) + "\n"
    if words:
        title = f"{words[issue]} #{issue}: {title}"

    found = CHANGELOG.search(body)
    if not found or SIGNATURE.split(found[1], maxsplit=1)[0].strip() != hand["Changelog"].strip():
        causes.append("the release would not read the `## Changelog` text back whole: a `## ` line, or a line that opens "
                      "as a signature, ends it, or another `## Changelog` line comes first.")
    causes += stray_keywords(title + "\n\n" + body, [k for k, word in words.items() if word == "Closes"])
    if causes:
        raise Refused(*causes)
    return title, body


def main(args):
    if len(args) != 3 or args[0] not in ("note", "body"):
        usage("usage: sh tools/run/build-note.sh note|body <issue|none> <scratch>")
    verb, issue, scratch = args
    if not re.fullmatch(r"none|[1-9][0-9]*", issue):
        usage(f"`{issue}` is not an issue number or `none`.")
    if not os.path.isdir(scratch):
        usage(f"no directory at {scratch}.")
    if git("rev-parse", "--show-toplevel").returncode:
        usage("the working directory is not in a git tree. Run this in the builder's tree.")
    try:
        if verb == "note":
            files = [(os.path.join(scratch, "build.md"), compose_note(issue, scratch))]
        else:
            title, body = compose_body(issue, scratch)
            files = [(os.path.join(scratch, "pr-body.md"), body), (os.path.join(scratch, "pr-title.txt"), title + "\n")]
    except Refused as e:
        for cause in e.args:
            print(f"build-note: {cause}", file=sys.stderr)
        print(f"build-note: refused, and {'build.md' if verb == 'note' else 'pr-body.md'} is as it was.", file=sys.stderr)
        return 1
    write_all(files)
    for path, _ in files:
        print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
