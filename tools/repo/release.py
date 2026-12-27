#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""release.py — the mechanical steps of an engine release.

`docs/process/how-to/cut-a-release.md` is the procedure and holds the reasons.
This script does the steps of it that need no judgment, so that a person or an
agent reads a few lines in place of each file. It covers an engine release that
keeps the taxonomy package. It opens no pull request and merges none.

  prepare <version>        On a clean branch `release-<version>`: move the
                           version in Cargo.toml, Cargo.lock and the recorded
                           fixtures, and draft the changelog entry from the
                           `## Changelog` text of each merged pull request.
                           A person then edits the entry.
  publish <version> <sha>  Wait for CI on the commit, run the release gate, tag
                           the commit, push the tag, wait for both workflows,
                           and then verify. A job that no hosted runner took is
                           run again. Any other failure stops here.
  verify <version>         Read the release page, one archive, crates.io, the
                           APT repository and the release index.
  text <version>           On a clean branch, after the release is out: run the
                           new installer, and move each install line, the
                           pinned digest and the rendered tutorial.

Each network read is a read. `publish` alone writes, and it writes one tag.
Scratch goes in a new directory under $HW_RELEASE_SCRATCH or the default
temporary directory, and it stays there.
"""
import concurrent.futures
import datetime
import hashlib
import html
import json
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.request

REPO = "headwater-ai/headwater"
SITE = "https://headwater.tools"
LINUX = "x86_64-unknown-linux-musl"
CHANGELOG = "site/changelog/index.html"
JSON_SCHEMA_GUIDE = "docs/how-to/use-the-json-schema-export-in-your-editor-and-ci.md"
# The files whose install lines name the release. The search of step 9 finds
# more lines, and `text` prints each one that it leaves.
INSTALL_FILES = [
    "README.md",
    "docs/tutorials/your-first-governed-corpus.md",
    "docs/how-to/wire-headwater-check-into-your-own-workflow.md",
    JSON_SCHEMA_GUIDE,
    "site/index.html",
    "site/install/index.html",
    "site/install.sh",
    "site/proof/index.html",
]
# A line that records what a past run printed, and never moves.
RECORD = re.compile(r"(Recorded|Each example ran) on \d{4}-\d\d-\d\d")
RERUNS = 5


def stop(message):
    sys.exit(f"release: {message}")


def run(*command, check=True):
    done = subprocess.run(command, capture_output=True, text=True)
    if check and done.returncode:
        stop(f"`{' '.join(command)}` exited {done.returncode}\n{(done.stdout + done.stderr)[-2000:]}")
    return done.stdout if check else done


def read(path):
    with open(path, encoding="utf-8", newline="") as handle:
        return handle.read()


def write(path, text):
    with open(path, "w", encoding="utf-8", newline="") as handle:
        handle.write(text)


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "headwater-release-check"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return answer.read()


def scratch():
    path = tempfile.mkdtemp(prefix="hw-release-", dir=os.environ.get("HW_RELEASE_SCRATCH"))
    print(f"scratch  {path}")
    return path


def workspace_version(text):
    return re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', text, re.M | re.S).group(1)


def whole(version):
    """The version with or without a `v`, and never a part of a longer number."""
    return re.compile(r"(?<![0-9.])(v?)" + re.escape(version) + r"(?![0-9])(?!\.[0-9])")


def clean_branch():
    if run("git", "status", "--porcelain").strip():
        stop("the tree has changes. Commit them first.")
    branch = run("git", "branch", "--show-current").strip()
    if branch in ("", "main"):
        stop("switch to a branch first.")
    return branch


# --- prepare ---------------------------------------------------------------

def inline(text):
    text = html.escape(text, quote=False)
    text = re.sub(r"`([^`]+)`", r"<code>\1</code>", text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    return re.sub(r"\[([^\]]+)\]\((https?://[^)\s]+)\)", r'<a href="\2">\1</a>', text)


def as_html(markdown):
    out = []
    for block in re.split(r"\n\s*\n", markdown.strip()):
        lines = block.strip().splitlines()
        if all(re.match(r"\s*[-*] ", line) for line in lines):
            items = "\n".join("    <li>" + inline(re.sub(r"^\s*[-*] ", "", line)) + "</li>" for line in lines)
            out.append(f"  <ul>\n{items}\n  </ul>")
        else:
            out.append("  <p>" + inline(" ".join(line.strip() for line in lines)) + "</p>")
    return "\n\n".join(out)


def changelog_texts(old):
    subjects = run("git", "log", "--reverse", "--format=%s", f"v{old}..origin/main").splitlines()
    texts = []
    for subject in subjects:
        number = re.search(r"\(#(\d+)\)$", subject)
        if not number:
            print(f"READ     a commit with no pull request: {subject}")
            continue
        body = json.loads(run("gh", "api", f"repos/{REPO}/pulls/{number.group(1)}"))["body"] or ""
        section = re.search(r"^## Changelog[ \t]*\n(.*?)(?=^## |\Z)", body.replace("\r", ""), re.M | re.S)
        text = section.group(1) if section else ""
        text = re.split(r"^(?:🤖|https://claude\.ai/)", text, maxsplit=1, flags=re.M)[0].strip()
        if not section:
            print(f"READ     #{number.group(1)} has no `## Changelog` heading: {subject}")
        elif re.fullmatch(r"none\.?", text, re.I):
            print(f"none     #{number.group(1)}")
        else:
            print(f"text     #{number.group(1)}")
            texts.append((number.group(1), text))
    return texts


def prepare(version):
    branch = clean_branch()
    if branch != f"release-{version}":
        stop(f"the branch is {branch}, and a release branch is named release-{version}.")
    run("git", "fetch", "-q", "origin", "--tags")
    if run("git", "merge-base", "--is-ancestor", "origin/main", "HEAD", check=False).returncode:
        stop("the branch does not hold origin/main.")
    manifest = read("engine/Cargo.toml")
    old = workspace_version(manifest)
    if old == version:
        stop(f"the workspace is at {version} already.")
    if old.split(".")[:2] != version.split(".")[:2]:
        print("HAND     this is not a patch release: move the `engine` line of .headwater/taxonomy.yml, step 1 of the guide.")

    write("engine/Cargo.toml", manifest.replace(f'version = "{old}"', f'version = "{version}"'))
    lock = read("engine/Cargo.lock")
    lock, count = re.subn(
        r'(name = "headwater-[a-z-]+"\nversion = ")' + re.escape(old) + '"', r"\g<1>" + version + '"', lock)
    write("engine/Cargo.lock", lock)
    print(f"version  {old} -> {version}, {count} crates in the lock")
    # `--locked` fails when the lock and the manifests disagree.
    run("cargo", "metadata", "--locked", "--offline", "--format-version", "1", "--manifest-path", "engine/Cargo.toml")

    named = run("git", "grep", "-lF", old, "--", "engine/crates/*/fixtures/*", check=False).stdout.split()
    if not named:
        stop(f"no recorded fixture names {old}, and three did at v0.20.1.")
    for path in named:
        text, moved = whole(old).subn(r"\g<1>" + version, read(path))
        if moved:
            write(path, text)
            print(f"fixture  {path}: {moved}")

    page = read(CHANGELOG)
    if f"<h2>v{version}</h2>" in page:
        stop(f"{CHANGELOG} has an entry for v{version} already.")
    entry = [f"  <h2>v{version}</h2>",
             f'  <p><a href="https://github.com/{REPO}/releases/tag/v{version}">A patch release</a>, '
             f"written on {datetime.date.today()}.</p>"]
    entry += [as_html(text) for _, text in changelog_texts(old)]
    write(CHANGELOG, page.replace("  <h2>", "\n\n".join(entry) + "\n\n  <h2>", 1))
    print(f"EDIT     {CHANGELOG}: the new entry is a draft.")
    print(run("git", "diff", "--stat"), end="")


# --- publish and verify ----------------------------------------------------

def wait_for_main(sha):
    while True:
        done = run("sh", "tools/run/ci-done.sh", sha, check=False)
        last = (done.stdout.strip().splitlines() or [""])[-1]
        if done.returncode == 0:
            if not last.endswith("green"):
                stop(last)
            print(last)
            return
        time.sleep(30)


def wait_for_release(version):
    tag, reruns = f"v{version}", 0
    while True:
        time.sleep(30)
        listed = run("gh", "api", f"repos/{REPO}/actions/runs?branch={tag}&event=push&per_page=20", check=False)
        if listed.returncode:
            continue
        runs = {r["name"]: r for r in json.loads(listed.stdout)["workflow_runs"]}
        if not {"Release", "Publish crates"} <= set(runs):
            continue
        if any(r["status"] != "completed" for r in runs.values()):
            continue
        bad = [r for r in runs.values() if r["conclusion"] != "success"]
        if not bad:
            for name in runs:
                print(f"workflow {name}: success")
            return
        for each in bad:
            jobs = json.loads(run("gh", "api", f"repos/{REPO}/actions/runs/{each['id']}/jobs?per_page=100"))["jobs"]
            failed = [j for j in jobs if j["conclusion"] not in ("success", "skipped")]
            # A job that no hosted runner took has no runner and ran no step.
            taken = [j["name"] for j in failed if j["runner_name"] or j["steps"]]
            if taken or not failed or reruns >= RERUNS:
                stop(f"{each['name']} ended in {each['conclusion']}: "
                     f"{', '.join(taken or [j['name'] for j in failed])}. {each['html_url']}")
            reruns += 1
            print(f"rerun    {reruns}: no runner took {', '.join(j['name'] for j in failed)}")
            run("gh", "run", "rerun", str(each["id"]), "--repo", REPO, "--failed")


def publish(version, sha):
    run("git", "fetch", "-q", "origin", "--tags")
    sha = run("git", "rev-parse", "--verify", f"{sha}^{{commit}}").strip()
    if run("git", "merge-base", "--is-ancestor", sha, "origin/main", check=False).returncode:
        stop(f"{sha} is not on origin/main.")
    if workspace_version(run("git", "show", f"{sha}:engine/Cargo.toml")) != version:
        stop(f"{sha} is not at version {version}.")
    if f"<h2>v{version}</h2>" not in run("git", "show", f"{sha}:{CHANGELOG}"):
        stop(f"the changelog at {sha} has no entry for v{version}.")
    at = run("git", "ls-remote", "origin", f"refs/tags/v{version}^{{}}").split()
    if at and at[0] != sha:
        stop(f"v{version} is on {at[0]} already.")
    if not at:
        wait_for_main(sha)
        print(run("sh", "tools/ci/release-gate.sh", sha).strip().splitlines()[-1])
        run("git", "tag", "-a", f"v{version}", "-m", f"Release v{version}", sha)
        run("git", "push", "origin", f"refs/tags/v{version}")
        print(f"tagged   v{version} on {sha}")
    wait_for_release(version)
    verify(version)


def archive(version, directory):
    """The Linux archive of the release, checked against its own digest file."""
    name = f"headwater-v{version}-{LINUX}.tar.gz"
    base = f"https://github.com/{REPO}/releases/download/v{version}/{name}"
    data, stated = fetch(base), fetch(base + ".sha256").decode().split()[0]
    digest = hashlib.sha256(data).hexdigest()
    if digest != stated:
        stop(f"{name} is {digest}, and its .sha256 file states {stated}.")
    path = os.path.join(directory, name)
    with open(path, "wb") as handle:
        handle.write(data)
    return path, digest


def verify(version):
    problems = []

    def judge(name, good, seen):
        print(f"{'ok' if good else 'FAILED':8} {name}: {seen}")
        if not good:
            problems.append(name)

    release = json.loads(run("gh", "api", f"repos/{REPO}/releases/tags/v{version}"))
    names = {asset["name"] for asset in release["assets"]}
    archives = {n for n in names if n.endswith((".tar.gz", ".zip"))}
    expected = {f"{n}.sha256" for n in archives} | {
        f"headwater_{version}_amd64.deb", "Packages", "Release", "InRelease", "Release.gpg"}
    judge("release page", len(archives) == 6 and expected <= names and not release["draft"], f"{len(names)} assets")
    latest = json.loads(run("gh", "api", f"repos/{REPO}/releases/latest"))["tag_name"]
    judge("latest release", latest == f"v{version}", latest)

    directory = scratch()
    path, digest = archive(version, directory)
    with tarfile.open(path) as packed:
        with packed.extractfile("headwater") as inside, open(os.path.join(directory, "headwater"), "wb") as out:
            out.write(inside.read())
    os.chmod(os.path.join(directory, "headwater"), 0o755)
    printed = run(os.path.join(directory, "headwater"), "--version").strip()
    judge("Linux archive", printed.split()[-1] == version, f"{printed}, sha256 {digest}")

    order = re.search(r'^ *order="([^"]+)"', read(".github/workflows/publish-crates.yml"), re.M).group(1)
    crates = re.findall(r"headwater-[a-z-]+", order)
    # The sparse index is what cargo reads. It holds one JSON line per version.
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        listed = pool.map(lambda crate: fetch(f"https://index.crates.io/he/ad/{crate}").decode(), crates)
        behind = [crate for crate, lines in zip(crates, listed) if f'"vers":"{version}"' not in lines]
    judge("crates.io", crates and not behind, ", ".join(behind) or f"{len(crates)} crates")

    packages = fetch(f"{SITE}/apt/dists/stable/main/binary-amd64/Packages").decode()
    judge("APT", f"Version: {version}\n" in packages, re.findall(r"^Version: .*", packages, re.M))
    judge("release index", f'"{version}"' in fetch(f"{SITE}/releases.json").decode(), f"{SITE}/releases.json")
    if problems:
        stop(f"v{version} is not complete: {', '.join(problems)}. Do not move the install text.")


# --- text ------------------------------------------------------------------

def text(version):
    clean_branch()
    old = re.search(r"HEADWATER_VERSION:-v([^}]+)\}", read("site/install.sh")).group(1)
    if old == version:
        stop(f"site/install.sh installs {version} already.")
    directory = scratch()
    _, digest = archive(version, directory)
    today = datetime.date.today().isoformat()
    for path in INSTALL_FILES:
        lines, moved = read(path).split("\n"), 0
        for at, line in enumerate(lines):
            if RECORD.search(line):
                continue
            new, count = whole(old).subn(r"\g<1>" + version, line)
            if count:
                new = re.sub(r"(against the v\S+ release on )\d{4}-\d\d-\d\d", r"\g<1>" + today, new)
                lines[at], moved = new, moved + count
        if not moved:
            stop(f"{path} names {old} nowhere, so the list in this script is out of date.")
        write(path, "\n".join(lines))
        print(f"moved    {path}: {moved}")

    guide = read(JSON_SCHEMA_GUIDE)
    guide, count = re.subn(r"\b[0-9a-f]{64}(?=  headwater\.tar\.gz)", digest, guide)
    if count != 1:
        stop(f"{JSON_SCHEMA_GUIDE} pins {count} archive digests, and this script moves one.")
    write(JSON_SCHEMA_GUIDE, guide)
    print(f"digest   {digest}")
    run("python3", "tools/site/render-tutorial.py")

    # The pages say that these lines ran, so run the installer of this branch.
    target = os.path.join(directory, "installed")
    done = subprocess.run(["sh", os.path.abspath("site/install.sh")], cwd=directory, capture_output=True, text=True,
                          env={**os.environ, "HEADWATER_INSTALL_DIR": target})
    printed = run(os.path.join(target, "headwater"), "--version").strip() if done.returncode == 0 else done.stderr
    if printed.split()[-1:] != [version]:
        stop(f"site/install.sh did not install {version}: {printed}")
    print(f"ran      site/install.sh: {printed}")

    left = run("git", "grep", "-nE", r"(^|[^0-9.])v?" + re.escape(old) + r"([^0-9]|$)", "--",
               "README.md", "docs", "site", ".github", "integrations", check=False).stdout
    for line in left.splitlines():
        if not line.startswith((CHANGELOG, "docs/probe-")):
            print(f"left     {line[:150]}")
    print(run("git", "diff", "--stat"), end="")


def main(arguments):
    verbs = {"prepare": (prepare, 1), "publish": (publish, 2), "verify": (verify, 1), "text": (text, 1)}
    if len(arguments) < 2 or arguments[0] not in verbs or len(arguments) != verbs[arguments[0]][1] + 1:
        sys.exit(__doc__)
    if not re.fullmatch(r"\d+\.\d+\.\d+", arguments[1]):
        stop(f"`{arguments[1]}` is not a version such as 0.20.2, with no `v`.")
    os.chdir(run("git", "rev-parse", "--show-toplevel").strip())
    verbs[arguments[0]][0](*arguments[1:])


if __name__ == "__main__":
    main(sys.argv[1:])
