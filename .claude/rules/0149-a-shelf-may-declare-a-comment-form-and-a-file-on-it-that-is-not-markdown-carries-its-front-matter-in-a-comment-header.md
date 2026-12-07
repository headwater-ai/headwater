---
paths:
  - 'engine/crates/doc/src/comment.rs'
  - 'engine/crates/census/src/census.rs'
  - 'engine/crates/census/src/shelves.rs'
  - 'engine/crates/meta/meta-schema.yml'
  - 'engine/crates/scaffold/src/fix.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[149 — A shelf may declare a comment form, and a file on it that is not Markdown carries its front matter in a comment header](../../docs/decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md) (`docs/decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md`) governs these files. A shelf may declare `comment: hash` or `comment: double_dash`. A file on that shelf that is not Markdown is then a document, and a comment header at its top holds its front matter. A sidecar file was refused. No person has accepted that document.

Read that document before you edit these files.
