<!-- headwater:generated relation_view. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file. -->

# Requirements: verified_by, proven_by, cited_in

One row for each path from each document of the shelf `verified_requirements` through the chain `verified_by`, then `proven_by`, then `cited_in`. A document that reaches nothing at a step has an empty cell there, and that cell is what this file is for.

A cell names the document, its lifecycle status, its state and the snapshot entry of `.headwater/observations.yml` that names it. A verification is `declared`, `observed`, `suspect` or `unknown`. A code path is `stamped`, `baseline`, `suspect` or `unstamped`. Any other edge holds `no stamp`.

| Requirements | verified_by | proven_by | cited_in |
|---|---|---|---|
| [HW-REQ-0001](0001-the-engine-reaches-no-network-at-check-time.md) · current · not observed | `HW-AC-0001` · unresolved |  |  |
| [HW-REQ-0002](0002-every-document-of-a-kind-that-requires-sections-carries-all-of-them.md) · current · not observed | `HW-AC-0002` · unresolved |  |  |
| [HW-REQ-0002](0002-every-document-of-a-kind-that-requires-sections-carries-all-of-them.md) · current · not observed | `section.required.missing` · no stamp |  |  |
| [HW-REQ-0003](0003-a-relation-target-written-as-the-path-of-a-document-is-reported-and-never-bound-as-an-anchor-onto-that-file.md) · current · not observed | `HW-AC-0003` · unresolved |  |  |
| [HW-REQ-0003](0003-a-relation-target-written-as-the-path-of-a-document-is-reported-and-never-bound-as-an-anchor-onto-that-file.md) · current · not observed | `relation.target.unresolved` · no stamp |  |  |
| [HW-REQ-0004](0004-the-graph-export-carries-the-member-patterns-of-a-list-anchor.md) · current · not observed | `HW-AC-0004` · unresolved |  |  |
| [HW-REQ-0005](0005-a-code-path-names-every-document-that-governs-it.md) · current · not observed | `HW-AC-0005` · unresolved |  |  |
