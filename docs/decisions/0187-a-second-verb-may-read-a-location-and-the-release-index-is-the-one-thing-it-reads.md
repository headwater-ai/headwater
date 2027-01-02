---
id: HW-DR-0187
status: current
status_since: 2026-12-23
summary: "`headwater releases` may read the release index from an `https://` location, through `headwater-fetch` and with no credential. The index names what the bytes must be and proves nothing about them, so the verb that fetches the bytes still checks them."
last_verified: 2026-12-25
title: "A second verb may read a location, and the release index is the one thing it reads"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - to: tools/site/release-index.py
      verified_revision: sha256:1e080d4976e05aa2ccf512abacf163aba2da86aa732078db354c1c50c2c3379b
    - to: tools/site/release-index-fixtures.sh
      verified_revision: sha256:1d04a3642da851764373855c22207b4981b3c75d1dd378a6530f0462ea313e93
  constrains:
    - HW-DR-0075
  traces_to:
    - HW-DR-0049
    - HW-DR-0042
    - engine/crates/cli/tests/releases.rs
    - engine/crates/cli/tests/network_boundary.rs
---

# A second verb may read a location, and the release index is the one thing it reads

## Context

[HW-DR-0075](0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) lets one verb reach the network. `headwater taxonomy vendor` can take a location, on the condition that the client lives in `headwater-fetch` and that only `headwater-cli` links that crate. No record says that a second verb can fetch.

[#1607](https://github.com/headwater-ai/headwater/issues/1607) asks for a second one. Two shipped scripts asked the GitHub API which release to install when this record was written: `integrations/headwater-check/resolve-version.sh` and `site/install.sh`. The API allows 60 requests an hour for each address when a caller sends no token. An installer on a shared runner meets that limit. The issue asks for one machine-readable index of the releases at a stable `https://` location, and for one engine verb that reads it. The adjudication of the issue on 2026-12-23 found that the verb is inside the boundary of HW-DR-0075 and that no record permits it.

The argument of HW-DR-0075 holds for this verb as it held for `vendor`. The property that the engine protects is that `headwater check` needs no network. `headwater releases` runs at installation or at an upgrade, and never inside the checking loop.

## Decision

**`headwater releases` may read the release index from a location.** It is the second verb that can fetch, and the release index is the one thing that it fetches.

**The boundary of HW-DR-0075 does not move.** The request goes through `headwater-fetch` and through no other client. The function there returns a body of bounded size. It keeps the time bounds, the redirect rule and the loopback rule that the crate states for `vendor`. The parse of the index is in `headwater-cli`, outside `headwater-fetch`. `engine/crates/cli/tests/network_boundary.rs` still holds that no other crate reaches `headwater-fetch`. A binary built without the `fetch` feature refuses a location in one line and still reads a path.

**The request carries no credential.** The index is public. The verb does not read the two variables of [HW-DR-0184](0184-the-vendor-credential-and-the-origin-that-may-receive-it-both-come-from-the-environment-and-only-the-first-request-carries-it.md), so no value of an adopter can reach the host of the index.

**The index is never the only check.** An index entry states a location and a digest. It proves nothing about the bytes at that location, and an index that somebody changed can state any digest. So `headwater taxonomy vendor --expect` still checks the artifact that it fetches against the digest, and an installer still hashes the engine archive that it downloads ([HW-DR-0022](0022-q22-the-integrity-posture-of-a-published-package.md)). `engine/crates/cli/tests/releases.rs` holds this with an index entry whose digest is not the digest of its artifact: the verb prints the entry, and `vendor` refuses it.

**The index is published at `https://headwater.tools/releases.json`.** The site deploy builds it from the list of releases and commits it nowhere, because it is a fold of the releases ([HW-DR-0049](0049-a-corpus-wide-fold-is-derived-and-never-stored.md)). [`headwater releases`](../interfaces/headwater-releases.md) states its format.

## Consequences

**The verb has no default location until the index is live.** #1607 lands in three changes. The first is the format and the verb, and `--index` is required there. The second publishes the index and gives the verb its default location. The third moves the two installers to the index. Until the second change, a caller names a path or a location.

**On 2026-12-25 the three changes became four.** The adjudication of that day cut the second change in two. The second change now publishes the index and gives the verb nothing. The site build writes the index with `tools/site/release-index.py`, and the built engine reads it before the deploy. Each release workflow then reads the live index for its own tag. The third change gives the verb its default location. It also makes a refusal escape the control characters of the index text that it prints. The fourth change moves the two installers to the index. Until the third change, a caller still names a path or a location.

**The change named fourth landed third, also on 2026-12-25.** The two installers now read the index, and the verb had no default location at that point. They are `integrations/headwater-check/resolve-version.sh` and `site/install.sh`. The first one reads it for `latest`, and the second one reads it when the engine range of a corpus excludes the default release. A release that a person names needs no index. Each one runs where no engine exists, so each one reads the index with its own reader and does not call the verb. When the index chose the release, the archive must match the digest of its index entry and also the checksum beside the archive. On a machine with no tool to compute a digest, `site/install.sh` says that it checked neither. Neither one follows the `location` of an entry. It builds the address from the release tag, because a changed index could name a location and also the digest that matches it. The change that gives the verb its default location was the one that remained.

**The last of the four changes gives the verb its default location, also on 2026-12-25.** The owner ruled the address that day: a released engine may use `https://headwater.tools/releases.json` as the default address of the release index. With no `--index`, `headwater releases` now reads that address, under the same bounds and with no credential. The same change makes each refusal of the verb escape the characters that a terminal obeys. The default waited for that, because a run with no `--index` quotes the text of an index that the caller did not choose. A released engine keeps the address that it was built with, so the site must continue to answer there.

**A third verb that fetches needs a record of its own.** This record permits one verb and one thing to fetch. It does not make the network a general capability of the binary.

**Note of 2027-01-02: a third verb has its record.** [HW-DR-0213](0213-a-repository-can-carry-a-wrapper-that-fetches-its-one-pinned-engine-and-the-wrapper-is-written-only-on-request.md) permits `headwater init --wrapper` to read the release index, under the bounds of this record and with no credential. It reads the digests of one engine release and fetches nothing else. The permission has an effect when [#3016](https://github.com/headwater-ai/headwater/issues/3016) lands. Until then, two verbs fetch.

**A fetch of a small text body is now a function of `headwater-fetch`.** It shares the request, the redirect loop and the bounds with the fetch of an artifact zip, and it unpacks nothing and writes no file.

**The first help screen gains one line.** [HW-DR-0042](0042-q42-what-one-screen-means-for-the-first-help-screen.md) records the revision of its ceiling in the same change.
