---
paths:
  - 'taxonomy-source/headwater-standard/assemblies/starter/assembly.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[53 — A package manifest declares no selection, a recipe declares one, and a flattened manifest records provenance](../../docs/decisions/0053-a-package-manifest-declares-no-selection-a-recipe-declares-one-and-a-flattened-manifest-records-provenance.md) (`docs/decisions/0053-a-package-manifest-declares-no-selection-a-recipe-declares-one-and-a-flattened-manifest-records-provenance.md`) governs these files. A manifest says what a package carries, a recipe says what a composer selected, and a flattened manifest records where it came from. Three enforcement points already hold the split, and this record names it as a rule rather than as specification prose. No person has accepted that document.

Read that document before you edit these files.
