---
id: HW-DR-0184
status: current
status_since: 2026-12-22
summary: "`taxonomy vendor` sends an `Authorization` value from one environment variable to the one origin that a second variable names. The declaration names neither, because a pull request edits it. No redirected request carries the value, and no output prints it."
last_verified: 2026-12-22
title: "184 — The vendor credential and the origin that may receive it both come from the environment, and only the first request carries it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: unevidenced
relations:
  governs:
    - engine/crates/fetch/src/credential.rs
  constrains:
    - HW-DR-0075
  traces_to:
    - HW-OBL-0115
---

# 184 — The vendor credential and the origin that may receive it both come from the environment, and only the first request carries it

## Context

`headwater taxonomy vendor` reads the address of the pinned package from `taxonomy.location` in `.headwater/taxonomy.yml` ([#2577](https://github.com/headwater-ai/headwater/issues/2577)). Some organizations keep their packages on a server that refuses a request with no credential. A clone in CI could not install such a package with one engine command.

The first proposal was one variable, and the engine sent it to the host of the declared location. That proposal gives the credential away. A pull request can edit the declaration to name a server of its author. CI then runs `vendor` with the variable set, and that server receives the credential. The digest check gives no protection, because it runs after the request, and the same pull request can edit the digest. In review, the change looks like a version bump.

## Decision

**Two environment variables hold the credential and its limit.** `HEADWATER_VENDOR_AUTHORIZATION` is the whole value of the `Authorization` header. `HEADWATER_VENDOR_ORIGIN` is the one origin that may receive it. The first without the second is an error, before any connection.

**No key of the declaration names, widens or turns off the origin.** The origin comes from the same place as the credential, so a person who can edit only the corpus cannot move it.

**They are two variables and not one.** A CI system masks a secret as one string. One variable with both values leaves the credential alone unmasked in a log.

**The first request carries the credential, and no redirected request does, to the same origin included.** This rule is stricter than a comparison at each hop. A comparison at each hop also gives the credential to a path that the server chose and the operator did not.

**The origin of the request comes from the parser that opens the connection.** The scheme, the host and the port must all be equal. A second parser that reads an address differently is the usual way around such a comparison.

**Where the origins are different, the fetch goes on without the credential, and one line says so.** An organization can then set both variables once and still fetch a public package.

**No output holds the credential.** A message also leaves out the user information, the query and the fragment of each address, because a signed address is a credential.

There is no login verb, no `.netrc` and no credential store.

## Consequences

The engine does not protect the variables from code that runs beside it. A pull request that edits the CI workflow can read them. So can one that runs its own code in a job that holds them. The adopter gives the secret only to a job that an untrusted change cannot edit.

A declared location at the bound origin receives the credential at any path. The operator trusted that server when they named it.

[HW-OBL-0115](../obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md) stays open. The credential proves the caller to the server, and it says nothing about who published the package.

Either of two needs opens this record again. One is an adopter whose server needs the header after a redirect, and who cannot state the final address. The other is an adopter who needs two private origins in one run.
