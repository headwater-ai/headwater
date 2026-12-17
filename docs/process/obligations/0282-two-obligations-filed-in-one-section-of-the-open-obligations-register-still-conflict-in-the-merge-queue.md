---
id: HW-OBL-0282
status: current
status_since: 2026-12-16
summary: "The register of open obligations is kept by hand with one bullet for each open record. Two pull requests that each file an obligation in one section still conflict on it, and no ruling covers that file yet."
last_verified: 2026-12-16
title: "Two obligations filed in one section of the open-obligations register still conflict in the merge queue"
waiting_on: ruling
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-DR-0154
---

# Two obligations filed in one section of the open-obligations register still conflict in the merge queue

## Context

[HW-DR-0154](../../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) rules that a list with one row for each document is not stored where documents take consecutive numbers. The owner chose that remedy for #2328 on 2026-12-14. Its third slice took the shelf indexes and the site navigation out of the tree.

`docs/spec/open-obligations.md` is a list of the same shape, and it is outside that ruling. A person keeps it by hand, with one bullet for each open obligation record. `tools/repo/obligation-register-fixtures.sh` requires that bullet, so a pull request that files an obligation edits the register too. Two pull requests that each file an obligation in one section add two bullets at one place, and the merge queue ejects the second. The adjudication of #2328 measured this in a scratch clone. No projection writes the file, so `committed: false` cannot reach it.

## Obligation

A ruling on the register is owed. Three answers are open. The register can become a projection that is not stored, as the shelf indexes are. The fixture can stop requiring a bullet for each record, so that the register names only what a reader outside this repository needs. Or the ejections can stay, and the second pull request merges `main` by hand.

## Discharge

This record is discharged when the owner rules on the register and the change that the ruling names lands. A queue run that shows two pull requests that each file an obligation in one section and land with no hand update is the evidence.
