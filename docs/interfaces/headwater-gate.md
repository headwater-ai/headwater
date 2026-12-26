---
id: HW-IFACE-headwater-gate
status: current
status_since: 2026-09-06
summary: "How a published read set carries a verdict to another tree, and why new documents stay outside its reach."
last_verified: 2026-08-25
title: "headwater gate"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/check/src/gate.rs
---

# headwater gate

## Synopsis

    headwater gate --read-set <path> [--now <date>] [--json] [--root <path>]

The verb takes the read-set path. It holds that artifact against the current tree and prints one verdict.

## Description

`headwater gate` reads the artifact that `headwater check --read-set` writes. It compares the recorded lock, clock rules, barriers, change-scoped rules and listed file hashes with the tree in front of it. It also compares each recorded expiry with the date it is asked about.

A verdict carries when the lock and every listed input still agree. No barrier or change-scoped rule may block it. Every windowed rule uses the recorded date, and the date asked about crosses no recorded expiry that voids. A moved lock, file, date, barrier, change-scoped rule, crossed expiry, missing file or unhashed input voids the verdict. A listed path that resolves outside the repository root, for example through a symlink, also voids the verdict. The gate does not read that path, and it reports the path with the reason `escaped`.

**An expiry voids a verdict on the day after its date.** An adoption task, a suppression directive and an `allow:` entry of `.headwater/corpora.yml` each hold through an `until` date. The read set names each one that the run read on an `expires` line: the kind, the date and what it is. An adoption task is named by its task identifier. A directive is named by its rule, path and line. An `allow:` entry is named by its rule and its pair of corpora. The date is inclusive. A gate asked about that date carries the verdict, and a gate asked about the next day voids it with the reason `expiry_crossed`. The reason names the kind, the allowance and the date. The comparison goes in the two directions. If the run saw an allowance that had lapsed, a gate asked about an earlier day when it was in force voids the verdict too. An allowance that had lapsed before the run stays lapsed on every later day, so the gate does not name it then.

**A conformance waiver is named, and it voids nothing.** `headwater check` writes one `expires` line for each waiver in the `conformance` block of `.headwater/taxonomy.yml`. A waiver changes the answer of `headwater conformance --level`, and it changes no finding of a check ([HW-OBL-0120](../obligations/0120-no-reader-takes-a-waiver-against-a-check-finding-so-one-arm-of-the-escape-partition-is-empty.md)). So the gate names a waiver whose date is crossed, in the report and in the `waivers` member of the JSON. The verdict and the exit status do not move for it. The gate does not read the `conformance` block. It takes each waiver from an `expires` line. If the `conformance` block did not read during the run, the read set lists no waiver. `headwater check --read-set` says so on standard error.

**A read set from an engine that writes no `expires` line lists no expiry.** Release 0.17.0 of the engine and every release before it write none. The gate cannot name an expiry from such an artifact, and it decides as it did before. Such an engine refuses an artifact that has an `expires` line, because it refuses every keyword it does not read.

The read set lists what the earlier run read. It never states that those were all documents in the earlier corpus. A new document can therefore escape this comparison, and every report states that limit.

The verb does not run the checks, walk the census or resolve the taxonomy. It hashes only the paths in the artifact. Text goes to standard output, and JSON names the verdict, reasons, waivers whose date is crossed, listed input count and the coverage limit. The JSON document states `version` `1.1`, which added the `waivers` member and the reason `expiry_crossed` to `1.0`.

## Preconditions

The read-set path must be readable and contain `lock` and `clock` lines. Every other line must use a keyword that this engine reads.

The current repository must carry a readable `.headwater/taxonomy.lock`. The lock digest is compared with the digest in the artifact.

The host must provide a date, or `--now` must provide one in `YYYY-MM-DD` form. A different date voids every recorded windowed rule. It also voids the verdict when the `until` date of a recorded adoption task, suppression or `allow:` entry is between the two dates.

## Options

| Option | What it does |
|---|---|
| `--read-set <path>` | Read the artifact from this path. The option is required. |
| `--now <date>` | Ask about this date instead of the system date. |
| `--json` | Write the JSON verdict instead of the text report. |
| `--root <path>` | Select the repository whose lock and listed files are read. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

`--format` is not an option of this verb. `--wide` is refused because the verb prints no help layout. Global `--help`, `--version`, `--build-label` and `--no-banner` are answered before the verb runs.

## Exit status

**0** means that the artifact was read and its verdict carries. The status does not claim that the current corpus is complete. A waiver whose date is crossed does not change this status, and the report names it.

**1** means that the command line or an input was refused, or that one of the recorded reasons voided the verdict. A crossed expiry of an adoption task, a suppression or an `allow:` entry is one such reason. The report still prints for a parsed artifact whose verdict does not carry.

**Those two halves put different bytes on different streams.** A voided verdict writes the whole report to standard output and nothing to standard error, under `--json` as under the report a person reads. A refusal writes nothing to standard output, and its account is one English sentence on standard error. So the property is that a refusal writes no document, and not that a non-zero exit writes none, which is what [HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

No environment variable reaches this verb. The repository, date and read-set path come from the command line, and the lock and file bytes come from the tree.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` | Read for the current lock digest. |
| `.headwater/corpora.yml` at the top level of the git work tree | Read and hashed where the read set names it as `repository:.headwater/corpora.yml`. A change to the skip list or to an exception voids the verdict. |
| `.headwater/taxonomy.lock` of each other corpus in the git work tree | Read and hashed where the read set names it under `repository:`, by its path from the git top level. The verb also runs the search for corpora again and compares the set of paths with the input `repository.corpora`. A corpus that somebody added, removed or resolved voids the verdict, and the reason names the input. |
| The `--read-set` path | Read as the recorded artifact. |
| Each `input` path in the artifact | Read and hashed under `--root`. The verb reads each path back exactly, whatever characters it holds, a space and a control character included. |

The verb writes no file and does not change the corpus or cache.

## See also

[`headwater check`](headwater-check.md) writes a read set with `--read-set`.

[The check layer](../spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict) defines the read set, its barriers and the limit of a carried verdict.

[`headwater conformance`](headwater-conformance.md) evaluates adoption of a package rather than carrying a prior check result.
