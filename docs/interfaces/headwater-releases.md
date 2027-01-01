---
id: HW-IFACE-headwater-releases
status: current
status_since: 2026-12-23
summary: "The format of the release index. The verb answers which versions of the engine or of one package the index lists, with each location and digest."
last_verified: 2027-01-01
title: "headwater releases"
provenance:
  warrant: asserted
  drafted_by: claude-fable-5-2
relations:
  governs:
    - engine/crates/cli/src/releases.rs
    - engine/crates/cli/src/strict_json.rs
    - engine/crates/cli/tests/releases.rs
  traces_to:
    - HW-DR-0187
    - HW-DR-0075
    - HW-DR-0022
    - HW-DR-0157
    - HW-DR-0043
---

# headwater releases

## Synopsis

    headwater releases [<package>] [--range <range>] [--index <path-or-location>]

The command reads one release index and writes one JSON object to standard output. With no package it answers the releases of the engine. With a package it answers the releases of that package.

## Description

`headwater releases` reads no corpus and writes no file. It reads a release index, which is one JSON document that lists the published versions of the engine and of each taxonomy package. A caller that has an engine asks it which versions there are, and what location and digest the index states for each one. [HW-DR-0187](../decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) rules that this verb can read the index from a location.

### The index format

The index is one JSON object with three members that this engine reads.

    {
      "format": 1,
      "engine": [
        {
          "version": "0.17.0",
          "targets": {
            "x86_64-unknown-linux-gnu": {
              "location": "https://example.org/headwater-0.17.0-x86_64-unknown-linux-gnu.tar.gz",
              "sha256": "<64 hexadecimal digits>"
            }
          }
        }
      ],
      "packages": {
        "headwater/standard": [
          {
            "version": "5.10.0",
            "location": "https://example.org/headwater-standard-5.10.0.zip",
            "digest": "sha256:<64 hexadecimal digits>"
          }
        ]
      }
    }

- `format` is the format version, and this page states format `1`. It is an integer.
- `engine` is the engine stream. It is an array with one entry for each engine release. An entry carries a `version` and a `targets` object. `targets` has one member for each platform target, and the name of the member is the target. Each target carries the `location` of one archive file and its `sha256`.
- `packages` is the package stream. It is an object with one member for each package, and the name of the member is the name of the package. Each member is an array with one entry for each release of that package. An entry carries a `version`, the `location` of the artifact zip, and the `digest`.

**The two digests are different things.** `sha256` is the SHA-256 of the bytes of the archive file, as 64 hexadecimal digits in lower case. A caller hashes the file that it downloads and compares. `digest` is the release digest of a package, which is `sha256:` and 64 hexadecimal digits in lower case. It is the `digest` of the `release.yml` record in the artifact, and it is not the hash of the zip file. It is the value that `headwater taxonomy vendor --expect` takes ([HW-DR-0022](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md)).

**A digest in the index is never the only check.** The index says what the bytes must be, and it proves nothing about the bytes at the location. `headwater taxonomy vendor <location> --expect <digest>` fetches the artifact and compares its record and its files with the digest. A caller that downloads an engine archive must hash it. A caller that makes this check refuses a file that does not match the digest of its entry.

**`location` is for a caller that has no rule of its own for the address.** It states where the file is. For a package, the caller gives both values to `headwater taxonomy vendor <location> --expect <digest>`. For an engine archive, the caller downloads the file from `location` and compares the SHA-256 of its bytes with `sha256`. When the location and the digest come from one index, a match shows that the file is the one that the index names. It does not show who made the file.

**The two installers that Headwater ships do not follow `location`.** They are the install script at `https://headwater.tools/install.sh` and the installer of the actions in `integrations/headwater-check` and `integrations/headwater-upkeep`. Each one can run where no engine exists, so it does not call this verb and reads the index with a reader of its own. When the index chooses the release, the installer takes the version and the digest from the index. A release that a person names needs no index. In both cases, the installer builds the address of the archive from the release tag. An index that somebody changed could name a location and also the digest that matches it, and the check would then prove nothing. On a machine with no tool that computes a SHA-256, the install script says that it did not check the archive, and it continues.

A version is one that this engine reads: one to three numbers, or a SemVer 2.0.0 version in full. The order of the entries in the index has no meaning.

**The index is JSON as RFC 8259 writes it, and the reader takes nothing else.** YAML, a comma after the last element, a comment and a number such as `0x1` are not JSON, and the verb refuses each one. A string can hold any character that JSON allows, written as the character or as an escape. A character outside the basic plane can be two `\u` escapes, which is the form that many JSON writers give by default. The reader skips a byte order mark before the document. It differs from the grammar in three places:

- An object that states one member twice is refused, and the refusal names the member. Two readers that each keep a different one would read two digests from one index.
- A value nested more than 64 arrays and objects deep is refused. The index is five levels deep.
- A `\u` escape that is half of a surrogate pair is refused, because it stands for no character.

`version`, `location`, `sha256` and `digest` are strings, and `format` is the number `1` with no fraction and no exponent. A member of another kind, such as a version written as the number `5`, is read as an absent member.

### What the reader does with an index it does not expect

- **A format version that it does not know.** The verb refuses the index, names the version that the index states and the version that this engine reads, and exits 1. It refuses an index with no `format` member the same way.
- **A member that it does not know.** The verb ignores it, at each level of the document, whatever JSON value it holds. A later release of the same format can thus add a member, and this engine still reads the index. The whole document must still be JSON, with no member stated twice in one object.
- **An entry that lacks a digest.** The verb refuses the whole stream that the caller asked for, names the entry and the member, and exits 1. It never prints a location without its digest, and it never prints the other entries of that stream in its place. A digest of the wrong shape is refused the same way. So are an entry with no `version` and a version that does not read. So are an entry or a target with no `location`, and an engine entry with no `targets`. An engine entry with an empty `targets` object states no archive, and the verb prints it with no target.
- **A version that a stream states twice.** The verb refuses the stream and names the version, because two entries of one version can state two digests.
- **A stream that is absent.** The verb refuses, and for a package it names each package that the index does list.

The verb reads only the stream that the caller asked for. A defect in the entries of the package stream thus does not stop an answer about the engine. The whole document must still be JSON, as this section states above.

### The answer

The answer is one JSON object, indented, with a newline at the end.

**The answer prints no character that a terminal obeys, apart from the line feeds of its layout.** A value of the index can hold such a character, for example a right-to-left override in a `location`. The verb writes it as a JSON escape, `\u202e`, so a parser gets back the exact value. The set is the one that [Exit status](#exit-status) lists for a refusal.

    {
      "format": 1,
      "package": "headwater/standard",
      "releases": [
        {
          "version": "5.10.0",
          "location": "https://example.org/headwater-standard-5.10.0.zip",
          "digest": "sha256:<64 hexadecimal digits>"
        }
      ]
    }

`format` is the format of the index that the verb read. For a package, `package` is its name, and each entry of `releases` carries `version`, `location` and `digest`. For the engine, the answer has no `package` member, and each entry carries `version` and `targets` as the index writes them. An entry never carries a member that this page does not state.

`releases` lists the highest version first, by the precedence of SemVer 2.0.0. The order of the index does not reach the answer. Two versions that differ only in build metadata have one precedence, and they keep the order that the index gives them.

`--range` keeps only the versions that satisfy a requirement range, such as `>=0.17 <0.18`. The verb reads a range through the function that reads the engine range of a package. A range thus has one reading in this engine. A pre-release satisfies a range only when the range names a pre-release of the same three numbers ([HW-DR-0157](../decisions/0157-a-package-version-is-read-as-semver-2-0-0-and-a-pre-release-satisfies-only-a-range-that-names-one.md)). With no `--range`, the answer lists every version of the stream, pre-releases included. A range that no version satisfies gives an empty `releases` array and exit 0. That is a fact about the index and not an error.

## Preconditions

The index is a file that the caller names, or a location that answers with the index. With no `--index`, it is the location that the site publishes. The binary reads a location only when it was built with the `fetch` feature, which is the default.

The site publishes the index at `https://headwater.tools/releases.json`. Each deploy of the site writes it from the list of releases. That location is the default of `--index`. A run with no `--index` thus reads the index of the published releases, and it needs a network.

## Options

| Option | What it does |
|---|---|
| `<package>` | The name of one package, as the index writes it. Without it the verb answers the engine stream. |
| `--range <range>` | Keep only the versions that satisfy this requirement range. A range is a list of comparators with a space between them, such as `>=5.6 <6`. |
| `--index <path-or-location>` | The index to read. The default is `https://headwater.tools/releases.json`, and the verb fetches it under the rules below. An empty value is a path that does not open, and it is not the default. A value that opens with `https://` or `http://` is a location. Any other value is a path, and [Exit status](#exit-status) says when a refusal does not print it. The verb fetches over https, and over plain http only from this machine. It follows at most 10 redirects under the same rule. It reads at most 4 MiB from a location, and a path has no bound. The time to read an index is linear in its size, apart from the sort of the answer. The bound on the size of a fetch is thus also a bound on the work. A connection must open within 10 s, and the whole fetch must end within 30 s. It sends no credential. |
| `--root <path>` | Accepted for the global parser. This verb reads nothing under it. |
| `--no-color` | Force plain text on both streams. The artifact carries no color at any setting. |
| `--no-banner` | Accepted and does nothing, since only the root help screen prints a masthead. |
| `--wide` | Refused. This verb renders no help of its own. |

## Exit status

**0** when the verb read the index and the stream. The answer is on standard output and standard error is empty. An answer with an empty `releases` array is still exit 0.

**1** when `--range` does not read as a requirement range, and the refusal names the range, unless it can be a signed address.

**1** when the index cannot be read. That is a path that does not open, a location that the fetch refuses, and a location that does not answer in time. A refusal of the default location names that location. It is also a body that is not UTF-8 text. **1** when the binary was built without the `fetch` feature and `--index` names a location or is absent. One line then names `headwater releases --index <path>` as the remedy.

A refusal names the path that does not open, unless the value can be a signed address ([#2719](https://github.com/headwater-ai/headwater/issues/2719)). [`headwater taxonomy`](headwater-taxonomy.md) states the three cases, and the forms of an address that can still be printed because each is also an ordinary path. The refusal then prints no part of the value, because the query of a signed address is a credential. So `ftp://h/a?sig=…` does not put its query in a log. A path that something is at is named in full, whatever characters it holds. So is an absent path that opens with `./`, `../`, `.\`, `..\`, `\` or one `/`.

The same three cases hold for `<package>` and for `--range`, which are not paths, so the disk is not read ([#2735](https://github.com/headwater-ai/headwater/issues/2735)). When the index lists no such package, or the range does not read, `[not shown]` replaces the value in the refusal. The refusal of such a range also omits the reason, because the reason quotes parts of the range.

**1** when the index is not JSON, and the refusal states the reason and the byte. **1** when the index is JSON and not an object, and when it states no format or a format other than `1`. **1** when the stream that the caller asked for is absent. **1** when an entry of that stream lacks a member that this page requires, states a digest of the wrong shape, or repeats a version.

On every exit 1, standard output is empty. A refusal is one or more English sentences on standard error and never a JSON document ([HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md)).

**A refusal prints no character that a terminal obeys.** A refusal can quote text of the index, and the caller does not always control the index. The verb prints the escape of such a character in its place, `\u{1b}` for the escape character. The set is each control character of C0 and C1 with the delete character, `U+2028`, `U+2029`, and the twelve bidirectional formatting characters. Those twelve are `U+061C`, `U+200E`, `U+200F`, `U+202A` to `U+202E` and `U+2066` to `U+2069`. A line feed is in the set, so text of the index never starts a line of its own. The rule covers the whole of the refusal, and thus also a path, a range and a package name that the caller gave.

**1**, and never 101, when standard output or standard error cannot be written.

## Environment

For an `https://` location the fetch honors the proxy that the first of `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` names, unless `NO_PROXY` excludes the host. A plain `http://` request never goes through a proxy.

The verb does not read `HEADWATER_VENDOR_AUTHORIZATION` or `HEADWATER_VENDOR_ORIGIN`. The index is public, and a request for it carries no credential.

`NO_COLOR` and `HEADWATER_NO_BANNER` reach the global parser as they do for every verb.

## Files

| File | Read or written | Why |
|---|---|---|
| the path that `--index` names | read | The release index, when the run gives `--index` and its value is a path. |

The verb writes no file, and it opens no file under the repository root.

## See also

[HW-DR-0187](../decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) rules that a second verb can read a location, and names the location where the index is published.

[`headwater taxonomy vendor`](headwater-taxonomy.md) takes a `location` and a `digest` from the answer and checks the bytes that it fetches.

[HW-DR-0075](../decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) states the boundary of the one crate that opens a socket.
