---
paths:
  - 'engine/crates/cli/src/engine_line.rs'
  - 'engine/crates/cli/tests/build_label.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A build label is a name of its own, and a corpus asks for it with the engine_label key](../../docs/decisions/0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md) (`docs/decisions/0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md`) governs these files. `HEADWATER_BUILD_LABEL` names one build of the engine, `headwater --build-label` prints it, and `engine_label` in `.headwater/taxonomy.yml` asks for it. The label never joins the version, and a `+` in the `engine:` range is refused. No person has accepted that document.

Read that document before you edit these files.
