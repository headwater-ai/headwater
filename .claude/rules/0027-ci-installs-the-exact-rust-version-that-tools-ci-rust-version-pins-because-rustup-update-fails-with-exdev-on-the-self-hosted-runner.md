---
paths:
  - 'tools/ci/toolchain.sh'
  - 'tools/ci/rust-version'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[CI installs the exact Rust version that tools/ci/rust-version pins, because rustup update fails with EXDEV on the self-hosted runner](../../docs/process/decisions/0027-ci-installs-the-exact-rust-version-that-tools-ci-rust-version-pins-because-rustup-update-fails-with-exdev-on-the-self-hosted-runner.md) (`docs/process/decisions/0027-ci-installs-the-exact-rust-version-that-tools-ci-rust-version-pins-because-rustup-update-fails-with-exdev-on-the-self-hosted-runner.md`) governs these files. A CI job that judges a branch installs the one Rust version that `tools/ci/rust-version` names. So a new stable release cannot change the verdict on a branch that nobody touched. It installs that version by name, because `rustup update` fails with EXDEV in the container of the self-hosted runner. No person has accepted that document.

Read that document before you edit these files.
