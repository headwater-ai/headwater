---
paths:
  - 'engine/crates/graph/src/comments.rs'
  - 'engine/crates/graph/src/anchors.rs'
  - 'engine/crates/scaffold/src/lib.rs'
  - 'engine/crates/graph/src/scope.rs'
  - 'engine/crates/check/src/citation.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[122 — comment-scan reads a citation in the comment syntax of its file, and a test_site scope says where to look](../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md) (`docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md`) governs these files. `comment-scan` reads a `#` comment in a shell, Python or YAML file, and `headwater new` writes `cited_in` onto such a file. The rule `relation.citation.undeclared` proposes the edge for a citation inside the declared `test_site` scope. No person has accepted that document.

Read that document before you edit these files.
