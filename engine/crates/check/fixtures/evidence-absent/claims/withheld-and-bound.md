---
id: NOTE-FIX-withheld-and-bound
status: current
summary: an evidenced claim with one edge the source withheld and one edge that resolves
provenance:
  warrant: accepted
  agency: human
  accepted_by: a.person
  evidence_basis: evidenced
relations:
  rests_on:
    - remote:withheld
    - evidence-absent.taxonomy.yml
---

# The claim with a withheld edge and a resolving one

One edge resolves, so the claim has its evidence. The withheld edge does not make the instance skip, because a skip is only for an edge that could be the evidence when no other edge is.
