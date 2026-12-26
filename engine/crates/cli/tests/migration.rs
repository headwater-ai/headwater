// SPDX-License-Identifier: Apache-2.0
//! The migration payload, from the manifest key that declares it to the report
//! that accounts it against a measured corpus.
//!
//! # The defect this file exists for
//!
//! A format with no caller is a schema that nobody has been forced to satisfy.
//! Before this file `contents.migrations` was a key that `taxonomy publish`
//! read and dropped: seven hand-written wrong payloads all published with exit
//! 0, digest and all, and a consumer would have fetched every one of them. So
//! the cases below are a caller. `fixtures/migration/1-to-2.yml` is a committed
//! payload that a run reads, and a change to the format that nothing else
//! notices fails here.
//!
//! # Why the accounting is the case that matters
//!
//! A step declares which of [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s six dimensions it remedies by the subject
//! it names, and a claim of that shape is worth nothing until something
//! measures it. So the first case publishes a candidate that moves three
//! lifecycle values, runs `taxonomy diff` over a corpus that carries all three,
//! and asserts that the documents the payload names are exactly the documents
//! that moved. The second case removes one step and asserts that the
//! document it covered is now named as covered by nothing, which is what stops
//! the first case from passing against an accounting that says "all of them"
//! whatever it is handed.
//!
//! # The root each case runs over
//!
//! This repository's own package, overlay and consumer declaration, over the
//! three documents of `fixtures/migration/docs`. Copied rather than committed a
//! second time, for the reason `diff.rs` gives: a taxonomy under `fixtures/` is
//! a schema that no gate holds current, and it would go stale in silence.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;
use common::pin;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/migration")
}

/// The candidate taxonomy every case publishes as 2.0.0.
///
/// One value splits in two, one is renamed, and one is removed. The three are
/// the three applications a step can have, and the committed payload carries one
/// step of each.
const CANDIDATE: [(&[&str], &[&str]); 4] = [
    (
        &[
            "    - {value: draft,      role: initial}",
            "    - {value: current,    role: live}",
            "    - {value: superseded, role: terminal-retained}",
            "    - {value: deprecated, role: terminal-retained}",
            "    - {value: discharged, role: terminal-retained}",
        ],
        &[
            "    - {value: outline,    role: initial}",
            "    - {value: settled,    role: live}",
            "    - {value: provisional}",
            "    - {value: superseded, role: terminal-retained}",
            "    - {value: discharged, role: terminal-retained}",
        ],
    ),
    (
        &[
            "      draft: the document is being written or argued over, and nothing may rely on it",
            "      current: the document states what holds now, and a reader may rely on it",
            "      superseded: a later document replaced this one, and the succession edge names it",
            "      deprecated: the document is no longer to be relied on, and nothing replaced it",
            "      discharged: the document recorded something the corpus owed, the corpus paid it, and the record is kept as the receipt",
        ],
        &[
            "      outline: the document is being written or argued over, and nothing may rely on it",
            "      settled: the document states what holds now and nobody is arguing with it",
            "      provisional: the document states what holds now and the argument is not closed",
            "      superseded: a later document replaced this one, and the succession edge names it",
            "      discharged: the document recorded something the corpus owed, the corpus paid it, and the record is kept as the receipt",
        ],
    ),
    (
        &[
            "      initial: draft",
            "      transitions: {draft: [current, deprecated], current: [superseded, deprecated, discharged]}",
        ],
        &[
            "      initial: outline",
            "      transitions: {outline: [provisional, settled], provisional: [settled, superseded], settled: [superseded, discharged]}",
        ],
    ),
    // The `standard` regime reads the same vocabulary, and a candidate that
    // moved only the `obligation` regime named three states its own vocabulary
    // no longer holds. `taxonomy resolve` refuses that, and since #2258 so does
    // `taxonomy publish`, which ran referential integrity alone before it.
    (
        &[
            "      initial: draft",
            "      transitions: {draft: [current, deprecated], current: [superseded, deprecated]}",
        ],
        &[
            "      initial: outline",
            "      transitions: {outline: [provisional, settled], provisional: [settled, superseded], settled: [superseded]}",
        ],
    ),
];

/// Every bundle line that reads `status: current`, which the candidate's
/// vocabulary no longer holds, and the number of them.
///
/// Six expectations and one `require_when`, across five bundles. Each reads
/// the live state, so each moves to `settled`, the value `current` mostly
/// became. Left as they were, the candidate is a package that `taxonomy
/// resolve` refuses for `expectation well-formedness` and `kind inheritance`,
/// and since #2258 `taxonomy publish` refuses it for the same reasons.
const READS_CURRENT: (&str, &str, usize) = ("{status: current", "{status: settled", 7);

/// The candidate that renames a kind and moves no facet value.
///
/// The adopter's overlay addresses `kinds.decision.language`, and that address
/// survives the rename: an overlay entry over a kind the base no longer
/// declares adds the kind back rather than failing to address anything. So
/// `addressability` stays preserved, and `classification` is the one dimension
/// that reports a document. That was measured rather than assumed, and the
/// opposite was written down first. The `decision-record` bundle addressed the
/// kind too, and it moves with the rename ([`BUNDLE_FOLLOWS_KIND`]).
///
/// The second edit names the kind the shelf carries and nothing else on that
/// line, for the reason [`address`] gives: an edit that quotes a whole shelf
/// declaration breaks on a member added to it that the case is not about.
///
/// The last three are the three relations that name the kind. Until #2258 the
/// `decision-record` bundle's `kinds.decision.facets` added a `decision` kind
/// back, so they read a declared name and referential integrity passed. That
/// kind had no purpose and no shelf, which `taxonomy resolve` refuses and the
/// publish now refuses too.
const KIND: [(&[&str], &[&str]); 5] = [
    (&["  decision:"], &["  ruling:"]),
    (&["kind: decision,"], &["kind: ruling,"]),
    // `conflicts_with`, `constrains` and `overrides` name the kind at both
    // ends, one edit each, because each edit replaces the first it meets.
    (
        &["    from: [decision]", "    to:   [decision]"],
        &["    from: [ruling]", "    to:   [ruling]"],
    ),
    (
        &["    from: [decision]", "    to:   [decision]"],
        &["    from: [ruling]", "    to:   [ruling]"],
    ),
    (
        &["    from: [decision]", "    to:   [decision]"],
        &["    from: [ruling]", "    to:   [ruling]"],
    ),
];

/// The one bundle address that reads the kind [`KIND`] renames, renamed with
/// it.
///
/// Left as it was, `kinds.decision.facets` in the `decision-record` bundle adds
/// a `decision` kind back with facets and nothing else: no purpose and no shelf.
/// A consumer who selects that bundle is refused at `taxonomy resolve` for
/// `purpose completeness` and `coverage`, and since #2258 so is the publish,
/// which reads every bundle the package ships. The rename belongs to the
/// release, so the bundle moves with the base.
const BUNDLE_FOLLOWS_KIND: [(&str, &str); 1] =
    [("  kinds.decision.facets:", "  kinds.ruling.facets:")];

/// The candidate that renames a kind one of the package's *bundles* declares.
///
/// `decision_register` is declared by `docs/taxonomies/design-spec/bundle.yml`
/// and by no other source of this package, so neither end of the rename is
/// visible in the base taxonomy: the base declares no `decision_register` to
/// move and no `ruling_register` to move it to. The rename is performed here in
/// the bundle, so the artifact the publish writes really does carry the new name
/// and really does not carry the old one.
///
/// Three edits and not one. The declaration is what a `kind` step names, and
/// `shelves.spec_series.kinds` and `relations.cites_evidence.from` are the two
/// other places in the bundle that name the kind rather than the facet value of
/// the same spelling.
///
/// **It was two edits until #582.** `relations.cites_evidence.from` was left
/// reading the old name, so the fixture's own package declared no
/// `decision_register` and still read one, and a consumer who selected this
/// bundle would have been refused for it. Nothing measured that: the publish
/// asked whether the shipped set merges and whether it commutes, and never
/// whether every name it reads is declared. The rule that now asks is what
/// found this, over a fixture whose doc comment already claimed the rename was
/// complete.
const BUNDLE_KIND: [(&str, &str); 5] = [
    ("  kinds.decision_register:", "  kinds.ruling_register:"),
    (
        "    kinds: [design_spec, decision_register, obligation_register]",
        "    kinds: [design_spec, ruling_register, obligation_register]",
    ),
    (
        "    from: [design_spec, decision_register, obligation_register]",
        "    from: [design_spec, ruling_register, obligation_register]",
    ),
    // `relations.builds_on` (5.0.0, HW-DR-0117) names the kind at both ends.
    (
        "    from: [design_spec, decision_register, obligation_register]",
        "    from: [design_spec, ruling_register, obligation_register]",
    ),
    (
        "    to:   [design_spec, decision_register, obligation_register]",
        "    to:   [design_spec, ruling_register, obligation_register]",
    ),
];

/// A payload whose one `kind` step moves the bundle-declared `decision_register`
/// to whatever target the case names.
fn register_payload(target: &str) -> String {
    format!(
        "# SPDX-License-Identifier: Apache-2.0\n\nmigration:\n  format: 1\n  from: \">=1 <2\"\n  \
         to: \">=2 <3\"\n\nsteps:\n  - subject: kind\n    from: decision_register\n    to: \
         [{target}]\n    because: >-\n      The register of settled decisions and the decisions \
         themselves were one\n      kind, and a reader of the shelf could not tell which one a \
         document was.\n"
    )
}

/// The candidate whose only break is a facet that became required.
///
/// The base gains an `audience` facet that nothing requires, and the
/// decision-record bundle adds it to `kinds.decision.facets.require`. That is
/// the class [#427](https://github.com/headwater-ai/headwater/issues/427)
/// names: the facet exists and is optional in the base, a bundle kind starts
/// requiring it, and every document of that kind stops validating. The three
/// documents of this fixture are decisions, so all three move.
///
/// No step of the migration vocabulary reaches this. `Subject` names a facet
/// value, a kind and an overlay address, and a facet that became required has
/// no old value for a `facet_value` step to move. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) (*The migration
/// payload*) states that absence and names what an adopter does instead, which
/// is what [`an_apply_leaves_an_adoption_block_that_infer_can_add_to`]
/// measures.
const FACET: [(&[&str], &[&str]); 1] = [(
    &[
        "  title:",
        "    role: name",
        "    type: string",
        "    required: false",
        "    volatility: stable",
    ],
    &[
        "  title:",
        "    role: name",
        "    type: string",
        "    required: false",
        "    volatility: stable",
        "  audience:",
        "    type: string",
        "    required: false",
        "    volatility: stable",
    ],
)];

/// The one edit that makes `audience` required of every decision.
const REQUIRES_AUDIENCE: [(&str, &str); 1] = [(
    "  kinds.decision.facets:\n    require: [title]",
    "  kinds.decision.facets:\n    require: [title, audience]",
)];

/// A payload that covers the transition and migrates nothing.
///
/// The one step this vocabulary can express over a facet nobody carried is a
/// re-statement: `to: []` reads as "nothing replaces the old value". Every
/// document of the corpus lies outside it, which `taxonomy diff` reports. The
/// payload is here so that `taxonomy migrate --apply` runs at all — an
/// artifact with no payload for the transition is refused, and the case below
/// is about the lock that a run which reaches the end leaves behind.
fn inert_payload() -> String {
    "# SPDX-License-Identifier: Apache-2.0\n\nmigration:\n  format: 1\n  from: \">=1 <2\"\n  to: \
     \">=2 <3\"\n\nsteps:\n  - subject: facet_value\n    facet: audience\n    from: audience\n    \
     to: []\n    task: >-\n      Say who each decision is written for.\n    because: >-\n      A \
     reader could not tell which decisions were written for them.\n"
        .to_string()
}

/// The candidate that renames a kind the adopter's overlay addresses.
///
/// The three `CANDIDATE` edits, and two more that rename the `specification`
/// kind and the shelf that carries it. Every value the corpus reads still
/// moves, so a run over this candidate writes a document and an overlay entry
/// in one set.
///
/// The new name is `norm` and not `standard`, which is what it was until the
/// publish began holding the payload against the package with every bundle it
/// ships. `docs/taxonomies/standards-spec/bundle.yml` declares
/// `add.kinds.standard`, and an `add` over a key the base declares is refused at
/// merge, so a base that renamed `specification` to `standard` would be a
/// package no consumer of that bundle could resolve. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) makes every subset
/// resolvable a property of the release, so the refusal is right and the
/// candidate was quietly wrong while nothing read a bundle here.
fn address() -> Vec<(&'static [&'static str], &'static [&'static str])> {
    let mut edits: Vec<(&[&str], &[&str])> = CANDIDATE.to_vec();
    edits.push((&["  specification:"], &["  norm:"]));
    // The kind the shelf names, and nothing else on that line. An edit that
    // quoted the whole `shelves.specifications` declaration is an edit that an
    // unrelated member added to it breaks, with a failure that says nothing
    // about why — #538 declaring a display name on every shelf broke exactly
    // that, on eight cases at once. `kind: specification` appears once in the
    // base and the edit above has already renamed the kind's own key.
    edits.push((&["kind: specification"], &["kind: norm"]));
    edits
}

/// The overlay entry every case in this file's last section is about.
///
/// This repository's own overlay addresses exactly one kind that the base
/// declares. It is `kinds.decision.language`, which
/// [Q27](../../../../docs/spec/decisions.md#q27--whether-a-decision-record-is-governed-prose)
/// added, and `specification` is the base kind it does not reach. This section
/// needs an entry over a base kind that the candidate renames, and the overlay's
/// one entry is over the wrong member: [`Root::without`] explains that renaming
/// `decision` takes three document rules off three documents and makes two
/// dimensions report the same set. The copied overlay therefore gains this one,
/// and it is an ordinary entry — a base kind with no identifier scheme, given
/// the scheme the same overlay declares two blocks above.
const ENTRY: &str = "\n  kinds.specification.identifier: {scheme: spec_id}\n";

/// A repository root that removes itself.
///
/// `label` names the case and not the target. Cargo runs the cases of one
/// target as threads of one process, so a directory keyed on the process
/// identifier alone is one that a second case removes while the first is
/// reading it.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-migration-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        // `.headwater/packages/headwater-standard/` is a vendored artifact since #366
        // (a real `release.yml`), and `taxonomy publish` now refuses to
        // publish a directory in that state — every case here calls it by
        // name, with no `--from`. The maintained source is
        // `taxonomy-source/headwater-standard/`, copied here to the path the
        // by-name lookup expects.
        copy(
            &repository.join("taxonomy-source/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        repoint_bundles(&at.join(".headwater/packages/headwater-standard"));
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        without_doctrine(&at.join("docs/taxonomies"));
        // The scratch package ships no template, and the reason is what every
        // case below does to it. `taxonomy publish` holds each template a
        // package ships against the taxonomy that package resolves to
        // ([#378](https://github.com/headwater-ai/headwater/issues/378)). These
        // cases rename a lifecycle value or a kind in the base and leave the
        // templates alone, which is a disagreement the reader is right to
        // report: a publisher who renames `draft` to `outline` moves the
        // thirteen templates with it. That is not what any case here measures,
        // so the copy drops them and the reader has nothing to say. What the
        // library's own templates are held to is
        // `resolve/tests/templates.rs::the_library_this_repository_ships_passes_its_own_reader`.
        without_templates(&at.join("docs/taxonomies"));
        copy(&fixtures().join("docs"), &at.join("docs"));
        for name in ["taxonomy.yml", "overlay.yml"] {
            let to = at.join(".headwater").join(name);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the declaration directory is there");
            std::fs::copy(repository.join(".headwater").join(name), to)
                .expect("the declaration copies");
        }

        // The overlay declares a governed scope, and no entry here matches
        // it. Both runs of `taxonomy diff` read the scope against this tree
        // and report the same patterns, so no finding of that rule moves
        // (#2118), and no stub stands under any pattern.
        pin(&at, "1.0.0");

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves: {resolved:?}");
        root
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    fn publish(&self, name: &str) -> Ran {
        let out = self.at.join("released").join(name);
        self.run(&["taxonomy", "publish", "--out", out.to_str().expect("utf-8")])
    }

    fn released(&self, name: &str) -> PathBuf {
        self.at.join("released").join(name)
    }

    /// Rewrite the package source into the candidate 2.0.0, with `payload` in
    /// `migrations/` and `contents.migrations` declaring it.
    ///
    /// The lock is not re-resolved afterwards, which is the state a real
    /// consumer is in: the lock names the version this repository took, and the
    /// artifact names the version somebody is proposing.
    fn candidate(&self, payload: Option<&str>) {
        self.candidate_of(&CANDIDATE, payload);
    }

    fn candidate_of(&self, edits: &[(&[&str], &[&str])], payload: Option<&str>) {
        let taxonomy = self
            .at
            .join(".headwater/packages/headwater-standard/taxonomy.yml");
        let mut text = std::fs::read_to_string(&taxonomy).expect("the taxonomy reads");
        for (from, to) in edits {
            let (from, to) = (from.join("\n"), to.join("\n"));
            assert!(text.contains(&from), "the base still carries `{from}`");
            text = text.replacen(&from, &to, 1);
        }
        assert!(text.contains("version: 1.0.0"), "the base is at 1.0.0");
        std::fs::write(
            &taxonomy,
            text.replacen("version: 1.0.0", "version: 2.0.0", 1),
        )
        .expect("the taxonomy writes");
        if edits.iter().any(|(from, _)| *from == CANDIDATE[0].0) {
            self.settle_bundles();
        }
        if edits.iter().any(|(from, _)| *from == KIND[0].0) {
            self.in_bundle("decision-record", &BUNDLE_FOLLOWS_KIND);
        }

        let manifest = self
            .at
            .join(".headwater/packages/headwater-standard/package.yml");
        let mut text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        text = text.replacen("version: 1.0.0", "version: 2.0.0", 1);
        if let Some(payload) = payload {
            let bundles = bundles_line();
            assert!(
                text.contains(&bundles),
                "the scratch manifest states `{bundles}`, which `repoint_bundles` wrote"
            );
            text = text.replacen(&bundles, &format!("{bundles}\n  migrations: migrations"), 1);
            let directory = self
                .at
                .join(".headwater/packages/headwater-standard/migrations");
            std::fs::create_dir_all(&directory).expect("the payload directory is there");
            std::fs::write(directory.join("1-to-2.yml"), payload).expect("the payload writes");
        }
        std::fs::write(&manifest, text).expect("the manifest writes");
    }

    /// Move every bundle line that reads `status: current` to the value the
    /// candidate's vocabulary holds in its place ([`READS_CURRENT`]).
    fn settle_bundles(&self) {
        let (from, to, expected) = READS_CURRENT;
        let library = self.at.join("docs/taxonomies");
        let mut moved = 0;
        let mut entries: Vec<_> = std::fs::read_dir(&library)
            .expect("the bundle library lists")
            .map(|entry| entry.expect("the entry reads").path().join("bundle.yml"))
            .filter(|path| path.is_file())
            .collect();
        entries.sort();
        for at in entries {
            let text = std::fs::read_to_string(&at).expect("the bundle reads");
            let found = text.matches(from).count();
            if found > 0 {
                moved += found;
                std::fs::write(&at, text.replace(from, to)).expect("the bundle writes");
            }
        }
        assert_eq!(
            moved, expected,
            "the bundles read `{from}` {expected} times"
        );
    }

    /// Rewrite one bundle of the package in place.
    ///
    /// [`Root::candidate_of`] rewrites the base taxonomy, and the cases about
    /// bundle-declared content need the other file. The authored package
    /// declares `contents.bundles: ../../docs/taxonomies` and
    /// [`repoint_bundles`] climbs it one further for the root #792 moved it
    /// to, so the bundles of this scratch root are the copied
    /// `docs/taxonomies` tree either way.
    fn in_bundle(&self, bundle: &str, edits: &[(&str, &str)]) {
        let at = self
            .at
            .join("docs/taxonomies")
            .join(bundle)
            .join("bundle.yml");
        let mut text = std::fs::read_to_string(&at).expect("the bundle reads");
        for (from, to) in edits {
            assert!(text.contains(from), "the bundle still carries `{from}`");
            text = text.replacen(from, to, 1);
        }
        std::fs::write(&at, text).expect("the bundle writes");
    }

    fn diff(&self, name: &str) -> Ran {
        let at = self.released(name);
        self.run(&[
            "taxonomy",
            "diff",
            at.to_str().expect("utf-8"),
            "--now",
            "2026-08-01",
        ])
    }

    fn migrate(&self, name: &str, flags: &[&str]) -> Ran {
        let at = self.released(name);
        let mut arguments = vec![
            "taxonomy",
            "migrate",
            at.to_str().expect("utf-8"),
            "--now",
            "2026-08-01",
        ];
        arguments.extend_from_slice(flags);
        self.run(&arguments)
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the document reads")
    }

    /// Write one document that takes the bundle-declared `decision_register`,
    /// and return the path it was written to.
    ///
    /// The three committed fixture documents are `decision`, which the base
    /// declares, so no case built on them alone reaches a document whose kind
    /// only a bundle declares. `shelves.spec_series` is heterogeneous and
    /// discriminated by `doc_type`, so this document holds its kind in a
    /// front-matter key — which is the byte a mechanical `kind` step rewrites.
    fn register(&self) -> &'static str {
        let path = "docs/spec/09-the-register.md";
        let at = self.at.join(path);
        std::fs::create_dir_all(at.parent().expect("it has a parent"))
            .expect("the shelf directory is there");
        std::fs::write(&at, REGISTER).expect("the document writes");
        path
    }

    /// Move the consumer declaration onto `version` and re-resolve.
    ///
    /// `taxonomy migrate` writes documents, the overlay and the lock's
    /// migration state, and it moves no pin. So an adopter takes the new
    /// version themselves and resolves, and every verb after that reads a lock
    /// built from the taxonomy they now take.
    fn takes(&self, version: &str) {
        let at = self.at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&at).expect("the consumer declaration reads");
        assert!(
            text.contains("\n  version: 1.0.0\n"),
            "the declaration pins 1.0.0 to start with:\n{text}"
        );
        std::fs::write(
            &at,
            text.replacen(
                "\n  version: 1.0.0\n",
                &format!("\n  version: {version}\n"),
                1,
            ),
        )
        .expect("the consumer declaration writes");
        let resolved = self.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the corpus resolves against the version it now takes: {resolved:?}"
        );
    }

    /// Rewrite the lock header's `version:` and nothing else.
    ///
    /// Legal, and that is the point of it. The header sits outside the digest
    /// over the `resolved` block, so a lock edited this way reads clean through
    /// `headwater_lock::read` and reaches the verb with a version pair nobody
    /// held. A real consumer arrives at the same state by re-running a
    /// migration that already succeeded and was resolved.
    ///
    /// The anchor takes `sources:` with it because the `resolved` block below
    /// carries a `version:` of its own at the same indent.
    fn heads(&self, version: &str) {
        let at = self.at.join(".headwater/taxonomy.lock");
        let text = std::fs::read_to_string(&at).expect("the lock reads");
        let was = "\n  version: 1.0.0\n  sources:\n";
        assert!(text.contains(was), "the lock header names 1.0.0:\n{text}");
        std::fs::write(
            &at,
            text.replacen(was, &format!("\n  version: {version}\n  sources:\n"), 1),
        )
        .expect("the lock writes");
    }

    /// Add one `add` entry to the copied overlay, under the `add:` block it
    /// already declares.
    fn addresses(&self, entry: &str) {
        let at = self.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&at).expect("the overlay reads");
        assert!(text.starts_with("# SPDX"), "the overlay is the copied one");
        let (before, after) = text
            .split_once("\nadd:\n")
            .expect("it declares an `add` block");
        std::fs::write(&at, format!("{before}\nadd:\n{entry}{after}")).expect("the overlay writes");
        let resolved = self.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the overlay with the entry resolves against the base: {resolved:?}"
        );
    }

    /// Drop one line from the copied overlay, and re-resolve.
    ///
    /// The one case that needs this is the kind rename. This repository's
    /// overlay binds a language regime to `decision`, and the base is what
    /// declares that kind, so a rename of it takes three document rules off
    /// three documents. `instance_validity` then reports the same documents
    /// that `classification` does, and a case meant to reach one half reaches
    /// both. The assertion fails loudly if the line ever goes away.
    fn without(&self, line: &str) {
        let at = self.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&at).expect("the overlay reads");
        assert!(text.contains(line), "the overlay still carries `{line}`");
        std::fs::write(&at, text.replacen(line, "", 1)).expect("the overlay writes");
        let resolved = self.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the overlay without the line resolves: {resolved:?}"
        );
    }

    /// Make one document of the corpus unwritable.
    ///
    /// A read-only file rather than a missing one, because a missing file is
    /// also a corpus a census never walked, and the case worth testing is the
    /// document a run named and then could not write.
    fn read_only(&self, path: &str) {
        let at = self.at.join(path);
        let mut permissions = std::fs::metadata(&at)
            .expect("the document is there")
            .permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&at, permissions).expect("the document locks");
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    fn dimension(&self, name: &str) -> String {
        self.out
            .lines()
            .find_map(|line| line.trim_start().strip_prefix(name))
            .map(|rest| rest.trim().to_string())
            .unwrap_or_else(|| panic!("the report names `{name}`: {self:?}"))
    }
}

/// Remove the `templates/` directory of every bundle under a copied library
/// tree. See the comment at the one call site for why.
fn without_templates(at: &Path) {
    for entry in std::fs::read_dir(at).expect("the copied library reads") {
        let entry = entry.expect("the entry reads");
        let templates = entry.path().join("templates");
        if templates.is_dir() {
            std::fs::remove_dir_all(&templates).expect("the templates directory is removed");
        }
    }
}

/// Drop the library's doctrine prose from a scratch copy of `docs/taxonomies`.
///
/// Since [#350](https://github.com/headwater-ai/headwater/issues/350) this
/// repository's overlay types each `doctrine.md` and the library index as
/// `library_doctrine`, so a scratch root that copies the library and the
/// overlay would add eight documents to every count its cases read. The cases
/// here measure the fixture corpus and not the doctrine, and nothing a case
/// runs reads a doctrine page, so the copy leaves them out.
fn without_doctrine(library: &Path) {
    let index = library.join("README.md");
    if index.is_file() {
        std::fs::remove_file(&index).expect("the library index is removed");
    }
    for entry in std::fs::read_dir(library).expect("the copied library reads") {
        let doctrine = entry.expect("the entry reads").path().join("doctrine.md");
        if doctrine.is_file() {
            std::fs::remove_file(&doctrine).expect("the doctrine page is removed");
        }
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

/// The committed payload, which is the artifact that pays the cost of the
/// format.
fn payload() -> String {
    std::fs::read_to_string(fixtures().join("1-to-2.yml")).expect("the committed payload reads")
}

/// The committed payload that carries a step over an overlay address.
fn addresses() -> String {
    std::fs::read_to_string(fixtures().join("addresses-1-to-2.yml"))
        .expect("the committed payload reads")
}

/// The one case the whole issue is about.
///
/// A step's remedy is fixed by its subject, and that is a claim until something
/// measures it. Here the candidate moves three lifecycle values, the corpus
/// carries two of them, `instance_validity` reports three documents, and the
/// payload names those three and no others.
///
/// The `BROKEN, 3 failed / 6 skipped` assertion is deliberately the loose
/// half. A payload that named nothing would still meet it, and the
/// accounting line below is where this case fails.
///
/// Nine instances and three documents. Three are `facet.value.not_permitted`
/// going from passed to failed, which is what "stopped validating" means. The
/// other six are `lifecycle.state.not_admitted` and
/// `warrant.acceptance.at_initial` going from passed to *skipped*, because the
/// value the document carries is outside the candidate's vocabulary and both
/// rules defer to the one above them (#1832). A skip is
/// a rule that declined to decide rather than a document that broke, and the
/// two are counted apart in the printed word for that reason.
/// [#221](https://github.com/headwater-ai/headwater/issues/221) held the
/// conflation this pins the fix for.
#[test]
fn the_payload_names_every_document_whose_validity_moved() {
    let root = Root::new("names-every-document");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(0), "{published:?}");

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.dimension("instance_validity"),
        "BROKEN, 3 failed / 6 skipped"
    );
    // The same nine breaks, read by the dimension that is a superset of the one
    // above, and the two lines are adjacent in the report. `consequence` said
    // `BROKEN, 6 of them` here until #396: one number over three failures and
    // three hand-offs, printed directly under a line that had already told
    // them apart.
    assert_eq!(
        ran.dimension("consequence"),
        "BROKEN, 3 failed / 6 skipped",
        "the superset dimension tells the same nine apart: {ran:?}"
    );
    assert!(
        ran.out.contains(
            "3 of the 3 documents a dimension reports as moved lie under a step of this payload"
        ),
        "{ran:?}"
    );

    // Every application arm, and the subject count each one reaches in this
    // corpus. Three counts rather than one, because a reading that answered the
    // same number for every step would satisfy a single assertion.
    for line in [
        "a closed choice the author settles, among `settled`, `provisional`",
        "2 documents of this corpus carry the old value",
        "mechanical, and it becomes `outline`",
        "1 document of this corpus carries the old value",
        "a re-statement, and nothing replaces the old value",
        "no document of this corpus carries the old value, so this step is a no-op here",
        "3 steps, 1 mechanical and 2 judgment-bearing",
        "remedies instance_validity, consequence",
    ] {
        assert!(
            ran.out.contains(line),
            "the report states `{line}`: {ran:?}"
        );
    }
}

/// The JSON form of `diff` accounts the payload the text report accounts
/// (#2030).
///
/// The same candidate and payload as the case above, read once more under
/// `--json`. The one payload is selected, its three documents all lie under a
/// step, every step's `reach` is a sentence the text report prints, and no
/// missing-payload sentence is owed.
#[test]
fn the_json_form_accounts_the_payload_the_report_accounts() {
    let root = Root::new("json-names-every-document");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    let text = root.diff("2.0.0");
    let at = root.released("2.0.0");
    let json = root.run(&[
        "taxonomy",
        "diff",
        at.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
        "--json",
    ]);
    assert_eq!(json.code, Some(0), "{json:?}");

    let document = headwater_yaml::load(&json.out)
        .unwrap_or_else(|errors| panic!("one JSON document: {errors:?}\n{json:?}"))
        .value;
    let member = |value: &'_ headwater_yaml::Value, key: &str| -> headwater_yaml::Value {
        value
            .as_map()
            .and_then(|map| map.get(key))
            .unwrap_or_else(|| panic!("`{key}` is a member: {value:?}"))
            .value
            .clone()
    };
    let word = |value: &headwater_yaml::Value| -> String {
        headwater_yaml::core_schema::as_str(value.as_scalar().expect("a scalar")).to_string()
    };
    assert_eq!(word(&member(&document, "missing_payload")), "null");
    let payloads = member(&document, "payloads");
    let payloads = payloads.as_seq().expect("`payloads` is a list");
    assert_eq!(payloads.len(), 1, "the one payload is selected: {json:?}");
    let accounting = &payloads[0].value;
    assert_eq!(word(&member(accounting, "moved")), "3");
    assert!(member(accounting, "unaccounted")
        .as_seq()
        .expect("a list")
        .is_empty());
    let steps = member(accounting, "steps");
    let steps = steps.as_seq().expect("`steps` is a list");
    assert_eq!(steps.len(), 3, "{json:?}");
    let reaches: Vec<String> = (steps.iter())
        .map(|step| word(&member(&step.value, "reach")))
        .collect();
    for reach in &reaches {
        assert!(
            text.out.contains(reach.as_str()),
            "the report states `{reach}`: {text:?}"
        );
    }
    // The three counts the case above reads off the report, each in one step,
    // so a document that wrote one sentence for every step fails here.
    for line in [
        "2 documents of this corpus carry the old value",
        "1 document of this corpus carries the old value",
        "no document of this corpus carries the old value, so this step is a no-op here",
    ] {
        assert!(
            reaches.iter().any(|reach| reach.contains(line)),
            "a step's `reach` states `{line}`: {reaches:?}"
        );
    }
}

/// The direction that stops the case above from being a green light for any
/// accounting at all.
///
/// One step is removed from the payload. The measurement is identical — the
/// same candidate, the same three documents — and the one document that step
/// covered is now covered by nothing, by name.
#[test]
fn a_document_no_step_names_is_named() {
    let root = Root::new("names-what-is-uncovered");
    assert_eq!(root.publish("1.0.0").code, Some(0));

    let full = payload();
    let step = [
        "  - subject: facet_value",
        "    facet: status",
        "    from: draft",
        "    to: [outline]",
    ]
    .join("\n");
    assert!(full.contains(&step), "the committed payload carries it");
    let (before, rest) = full.split_once(&step).expect("the step is there");
    let after = rest
        .split_once("  # A re-statement")
        .expect("the step after it is there")
        .1;
    root.candidate(Some(&format!("{before}  # A re-statement{after}")));

    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(0), "{published:?}");
    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.dimension("instance_validity"),
        "BROKEN, 3 failed / 6 skipped",
        "the corpus and the candidate are the ones the case above measured: {ran:?}"
    );
    assert!(
        ran.out.contains(
            "1 of the 3 documents a dimension reports as moved lie under no step of this payload"
        ),
        "{ran:?}"
    );
    assert!(
        ran.out
            .contains("docs/decisions/0003-the-document-still-being-written.md"),
        "the uncovered document is named: {ran:?}"
    );
}

/// A closed choice with nothing that settles it stops the publish.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) emits the judgment half "as a task list with the affected documents
/// attached". A step that leaves a choice and names no task is a question that
/// list would never carry.
#[test]
fn a_closed_choice_with_no_task_stops_the_publish() {
    let root = Root::new("choice-with-no-task");
    let full = payload();
    let task = [
        "    task: >-",
        "      Say whether the argument this document makes is closed. A document that a",
        "      reader may rely on and still argue with is `provisional`. One that nobody",
        "      is arguing with is `settled`.",
        "",
    ]
    .join("\n");
    assert!(full.contains(&task), "the committed payload carries it");
    root.candidate(Some(&full.replacen(&task, "", 1)));

    let ran = root.publish("2.0.0");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.err.contains("nothing was published"), "{ran:?}");
    assert!(
        ran.err
            .contains("a choice with no `task` beside it is a question nobody was asked"),
        "{ran:?}"
    );
    assert!(
        !root.released("2.0.0").exists(),
        "a refused publish writes no artifact"
    );
}

/// A step whose source is still declared in the taxonomy being published
/// renames something that did not move.
///
/// This is the half a publisher can check and a consumer cannot. It runs
/// against the candidate that keeps `draft`, so the step is the only route to
/// the refusal.
#[test]
fn a_source_the_taxonomy_still_declares_stops_the_publish() {
    let root = Root::new("source-still-stands");
    let full = payload();
    let step = ["from: draft", "    to: [outline]"].join("\n");
    assert!(full.contains(&step), "the committed payload carries it");
    root.candidate(Some(&full.replacen(
        &step,
        &["from: superseded", "    to: [outline]"].join("\n"),
        1,
    )));

    let ran = root.publish("2.0.0");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains(
            "still declares that facet_value, so the step renames something that did \
                      not move"
        ),
        "{ran:?}"
    );
}

/// The digest covers the payload, so the migration a consumer applies is the
/// one the publisher took the digest over.
#[test]
fn the_release_record_covers_the_payload() {
    let root = Root::new("record-covers-it");
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let at = root.released("2.0.0");
    assert!(at.join("migrations/1-to-2.yml").is_file(), "it is carried");
    let record = std::fs::read_to_string(at.join("release.yml")).expect("the record reads");
    assert!(
        record.contains("path: migrations/1-to-2.yml"),
        "the record names it: {record}"
    );

    // The check that makes the record more than a listing: an edited payload is
    // an artifact that is not what its own record says it is, and `diff` refuses
    // to measure against one.
    std::fs::write(at.join("migrations/1-to-2.yml"), "migration: {}\n").expect("the edit writes");
    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("the artifact is not what its own release record says it is"),
        "{ran:?}"
    );
}

/// A major upgrade that ships no payload says so, with the number of documents
/// it left the consumer.
#[test]
fn a_major_upgrade_with_no_payload_is_reported() {
    let root = Root::new("no-payload-at-all");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(
            "the artifact ships no migration payload for 1.0.0 to 2.0.0, and 3 documents stopped \
             validating"
        ),
        "{ran:?}"
    );
}

/// The other subject a step can name, over the dimension it is a remedy for.
///
/// This candidate renames a kind and moves no facet value, so
/// `instance_validity` is preserved and `classification` is the only dimension
/// that reports a document. The accounting therefore comes from the
/// classification half alone, which no other case reaches.
///
/// The isolation is built rather than assumed. [Q27](../../../../docs/spec/decisions.md#q27--whether-a-decision-record-is-governed-prose)
/// binds the house language regime to `decision`, and that kind comes from the
/// base, so the copied overlay is what takes three rules off three documents
/// when the rename lands. [`Root::without`] removes the line first.
#[test]
fn a_kind_step_is_accounted_against_classification() {
    let root = Root::new("kind-step");
    root.without("  kinds.decision.language:            ste_house\n");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload =
        std::fs::read_to_string(fixtures().join("kinds-1-to-2.yml")).expect("the payload reads");
    root.candidate_of(&KIND, Some(&payload));
    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(0), "{published:?}");

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(ran.dimension("classification"), "BROKEN, 3 of them");
    assert_eq!(
        ran.dimension("instance_validity"),
        "preserved",
        "the other half contributes nothing here, or this case proves neither: {ran:?}"
    );
    for line in [
        "kind decision",
        "mechanical, and it becomes `ruling`",
        "remedies classification",
        "3 documents of this corpus carry the old value",
        "3 of the 3 documents a dimension reports as moved lie under a step of this payload",
    ] {
        assert!(
            ran.out.contains(line),
            "the report states `{line}`: {ran:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Which taxonomy each half of a payload step is held against.
// ---------------------------------------------------------------------------

/// A rename a bundle declares both ends of publishes.
///
/// The publisher moved `decision_register` in `design-spec/bundle.yml`, so after
/// the edit no source of this package declares the old name and one source
/// declares the new one. The payload that states the move is correct and
/// complete, and it is the payload a publisher of an optional shelf writes.
///
/// Held against the base taxonomy alone the target end is invisible — the base
/// declares three kinds and neither of these is one of them — so before
/// [#194](https://github.com/headwater-ai/headwater/issues/194) this refused
/// with `the taxonomy this publishes declares no kind` and a publisher of a
/// bundle had no correct payload to write. The target is now held against the
/// base with every bundle the package ships, which is the most any consumer
/// selects.
#[test]
fn a_rename_of_a_kind_a_bundle_declares_publishes() {
    let root = Root::new("bundle-kind-renamed");
    root.in_bundle("design-spec", &BUNDLE_KIND);
    let payload = format!(
        "{}\n  - subject: overlay_address\n    from: kinds.decision_register\n    to: \
         [kinds.ruling_register]\n    because: >-\n      An overlay entry under the old address \
         adds the old kind back rather than\n      failing to address anything.\n",
        register_payload("ruling_register")
    );
    root.candidate_of(&[], Some(&payload));

    let ran = root.publish("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

/// The widening of the target half is a widening and not a deletion.
///
/// The same candidate, and a target that no source of the package declares —
/// not the base and not any of the six bundles. The publish refuses, and the
/// message says which set was asked. Without this case
/// [`a_rename_of_a_kind_a_bundle_declares_publishes`] is satisfied by removing
/// the target check outright.
#[test]
fn a_target_no_bundle_declares_stops_the_publish() {
    let root = Root::new("bundle-kind-no-target");
    root.in_bundle("design-spec", &BUNDLE_KIND);
    root.candidate_of(&[], Some(&register_payload("no_source_declares_this")));

    let ran = root.publish("2.0.0");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.err.contains("nothing was published"), "{ran:?}");
    assert!(
        ran.err.contains("nor any bundle it ships"),
        "the message names the set the target was held against: {ran:?}"
    );
    assert!(
        !root.released("2.0.0").exists(),
        "a refused publish writes no artifact"
    );
}

/// The two halves are held against two taxonomies, and this is the case that
/// says the asymmetry is deliberate.
///
/// The bundle is left declaring `decision_register`, and the payload says it
/// became `specification`. Nothing moved for the consumers who selected that
/// bundle, so the step is wrong for them — and the publish accepts it, because
/// the source half is held against the base alone.
///
/// The base alone is what a consumer who selects no bundle resolves, and a
/// bundle is add-only ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#customization-by-composition)),
/// so a value the base declares is declared under every selection. That is what
/// "renames something that did not move" means, and it is the only reading of it
/// a publisher can certify. A value only a bundle declares moved for the
/// consumers who selected that bundle and for no other, and a payload step
/// states no condition. Widening this half would refuse the migration [distribution and federation](../../../../docs/spec/distribution-and-federation.md)
/// most expects instead: content moving out of the base and into a bundle, told
/// to base-only consumers as a re-statement.
///
/// `headwater taxonomy diff` is the end that holds both the consumer's taxonomy
/// and the artifact's and can decide it, and
/// [#388](https://github.com/headwater-ai/headwater/issues/388) is that work.
/// A later change that makes the two halves symmetric fails here.
#[test]
fn a_source_only_a_bundle_declares_is_not_the_publishers_to_refuse() {
    let root = Root::new("bundle-source-stands");
    root.candidate_of(&[], Some(&register_payload("specification")));

    let ran = root.publish("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        std::fs::read_to_string(
            root.released("2.0.0")
                .join("bundles/design-spec/bundle.yml")
        )
        .expect("the published bundle reads")
        .contains("kinds.decision_register:"),
        "the artifact still declares the kind the step says moved"
    );
}

// ---------------------------------------------------------------------------
// `taxonomy migrate --apply`: the half that writes.
// ---------------------------------------------------------------------------

/// The committed payload with its closed choice made mechanical.
///
/// The committed one has exactly one mechanical step and it reaches exactly one
/// document, so no case built on it can tell a run that writes one file from a
/// run that writes a set. `current` reaches two documents, and turning its
/// choice into a single target turns it into a step the engine applies.
fn two_document_payload() -> String {
    let full = payload();
    let choice = [
        "    to: [settled, provisional]",
        "    task: >-",
        "      Say whether the argument this document makes is closed. A document that a",
        "      reader may rely on and still argue with is `provisional`. One that nobody",
        "      is arguing with is `settled`.",
    ]
    .join("\n");
    assert!(full.contains(&choice), "the committed payload carries it");
    full.replacen(&choice, "    to: [settled]", 1)
}

/// The case the whole issue is about, and the one it would be worst to get
/// wrong in the other direction.
///
/// A mechanical step writes the documents it covers. A judgment step writes
/// nothing, and that is asserted against the *bytes* of the two documents the
/// closed choice names rather than against a line of the report.
#[test]
fn the_mechanical_step_writes_and_a_judgment_step_writes_nothing() {
    let root = Root::new("apply-writes-the-mechanical-half");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let live = root.read("docs/decisions/0001-the-live-document.md");
    let second = root.read("docs/decisions/0002-the-second-live-document.md");
    let written = root.read("docs/decisions/0003-the-document-still-being-written.md");
    assert!(written.contains("status: draft"), "the fixture is at draft");

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("wrote 1 value in 2 files"), "{ran:?}");

    assert!(
        root.read("docs/decisions/0003-the-document-still-being-written.md")
            .contains("status: outline"),
        "the mechanical step wrote its one target"
    );
    assert_eq!(
        root.read("docs/decisions/0001-the-live-document.md"),
        live,
        "a closed choice is settled by an author, and `--apply` wrote this document"
    );
    assert_eq!(
        root.read("docs/decisions/0002-the-second-live-document.md"),
        second,
        "a closed choice is settled by an author, and `--apply` wrote this document"
    );
    assert!(
        ran.out.contains("2 tasks for an author"),
        "the judgment half is emitted as a task list: {ran:?}"
    );
    assert!(
        ran.out
            .contains("Say whether the argument this document makes is closed"),
        "the task carries its own text: {ran:?}"
    );
}

/// A run without `--apply` reports the same thing and writes nothing.
#[test]
fn a_run_without_apply_writes_no_document() {
    let root = Root::new("apply-is-required");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let before = root.read("docs/decisions/0003-the-document-still-being-written.md");
    let ran = root.migrate("2.0.0", &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out
            .contains("1 value in 2 files would be written. Nothing was: pass `--apply`"),
        "{ran:?}"
    );
    assert_eq!(
        root.read("docs/decisions/0003-the-document-still-being-written.md"),
        before
    );
}

/// The bar the issue set, tested where it can fail.
///
/// Two documents lie under one mechanical step and one of them cannot be
/// written. The run refuses and names it, and the other document is byte for
/// byte what it was. A writer that wrote as it went would have written that
/// document before it reached the one it could not, and the tree would then be
/// half migrated with nothing recording which half.
#[test]
fn a_document_that_cannot_be_written_leaves_every_other_document_as_it_was() {
    let root = Root::new("half-written");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&two_document_payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    // Three documents lie under the two mechanical steps, which is what makes
    // the assertion below about a set rather than about one file. The
    // unwritable one is the middle of the three in path order, so one document
    // sits before it and one after: a writer that wrote as it went would have
    // written the first and not the third.
    let planned = root.migrate("2.0.0", &[]);
    assert_eq!(planned.code, Some(0), "{planned:?}");
    assert!(
        planned.out.contains("3 values in 4 files would be written"),
        "{planned:?}"
    );

    let first = "docs/decisions/0001-the-live-document.md";
    let second = "docs/decisions/0002-the-second-live-document.md";
    let third = "docs/decisions/0003-the-document-still-being-written.md";
    let before = root.read(first);
    let after = root.read(third);
    root.read_only(second);

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains(second),
        "the refusal names the file it could not write: {ran:?}"
    );
    assert!(
        ran.err
            .contains("a file of this migration cannot be written, so none was"),
        "{ran:?}"
    );
    assert_eq!(
        root.read(first),
        before,
        "the document before the unwritable one is exactly what it was"
    );
    assert_eq!(root.read(third), after, "and so is the document after it");
    assert!(
        root.read(second).contains("status: current"),
        "the unwritable document did not move either"
    );
}

/// A kind a homogeneous shelf carries has no byte to rewrite, and the run says
/// which shelf carries it rather than reporting nothing.
#[test]
fn a_kind_the_shelf_carries_is_named_and_no_document_is_written() {
    let root = Root::new("kind-by-placement");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload =
        std::fs::read_to_string(fixtures().join("kinds-1-to-2.yml")).expect("the payload reads");
    root.candidate_of(&KIND, Some(&payload));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let before = root.read("docs/decisions/0001-the-live-document.md");
    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(
            "takes its kind from `decisions`, which is homogeneous, so the document declares \
             the kind nowhere. The remedy is to move the file"
        ),
        "{ran:?}"
    );
    assert!(
        ran.out.contains("wrote 0 values in 1 file"),
        "no document moved, and the lock still records the migration: {ran:?}"
    );
    assert_eq!(
        root.read("docs/decisions/0001-the-live-document.md"),
        before
    );
}

/// HW-DR-0046: `--apply` writes `adoption.from` as `{version, digest}` and
/// `adoption.to` as the target version, read off the pin `.headwater/
/// taxonomy.yml` still carries at the moment this run reads it.
#[test]
fn apply_records_the_migration_state_in_the_lock() {
    let root = Root::new("records-the-migration-state");
    let digest = root
        .read(".headwater/taxonomy.yml")
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest: "))
        .expect("the fixture's consumer declaration pins a digest")
        .to_string();
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out
            .contains("the lock records this migration on `--apply`"),
        "the run states it: {ran:?}"
    );

    let lock =
        std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert!(
        lock.contains(&format!(
            "adoption:\n  from:\n    version: 1.0.0\n    digest: \"{digest}\"\n  to: 2.0.0\n"
        )),
        "the block states what this run measured: {lock}"
    );
}

/// The whole sentence `migrate` prints when nothing pins the artifact.
///
/// Asserted entire, and not as a prefix of itself. The clause this constant
/// replaced said `taxonomy vendor` pins the digest, and the assertion below
/// stopped one word before it, so a false remedy stood in the engine's own
/// output with a passing case over it. A prefix cannot see the end of a
/// sentence, so the end of the sentence is what the case now carries.
const NO_PIN_REMEDY: &str = "  `.headwater/taxonomy.yml` pins no digest, so this run cannot write \
                             a verifiable `adoption.from` (HW-DR-0046). Take the digest the \
                             publisher states and write it as `taxonomy.digest` in \
                             `.headwater/taxonomy.yml`, by hand or with `headwater taxonomy vendor \
                             <dir-or-location> --expect <digest>`, and a later run of this verb \
                             records the migration. Every other file below is still written on \
                             `--apply`";

/// A run with no digest pinned writes every other file and leaves the lock
/// exactly as it was, rather than writing a `from` this run cannot verify.
///
/// It also holds the remedy that run prints, by performing it. After the first
/// run, `taxonomy vendor --expect <digest>` is run on the artifact this case
/// published: the check passes, the artifact installs, and the pin is recorded
/// (#1063). The same `migrate --apply` is run again, and the lock records the
/// `adoption.from` the first run could not write. So the sentence is measured
/// at both ends rather than quoted from the source beside it.
#[test]
fn apply_with_no_pinned_digest_writes_no_migration_state() {
    let root = Root::new("no-digest-no-lock-write");
    let consumer = root.read(".headwater/taxonomy.yml");
    assert!(
        consumer.contains("digest: "),
        "the fixture pins one to start with"
    );
    let unpinned = consumer
        .lines()
        .filter(|line| !line.trim_start().starts_with("digest: "))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(root.at.join(".headwater/taxonomy.yml"), unpinned)
        .expect("the consumer declaration writes");

    let published = root.publish("1.0.0");
    assert_eq!(published.code, Some(0));
    let at = published
        .out
        .find("sha256:")
        .expect("the publish prints the digest it wrote");
    let digest = published.out[at..at + "sha256:".len() + 64].to_string();
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let before =
        std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(NO_PIN_REMEDY),
        "the run states why, and the whole sentence stands: {ran:?}"
    );
    assert!(
        ran.out.contains("wrote 1 value in 1 file"),
        "every other file is still written: {ran:?}"
    );
    assert_eq!(
        std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads"),
        before,
        "and the lock is byte for byte what it was"
    );

    // The remedy, performed by the verb it names. A passing `--expect` check
    // installs the artifact and records the digest it verified (#1063).
    //
    // The maintained source moves aside first and comes back after. `taxonomy
    // vendor` refuses to write over a `.headwater/packages/<name>` that carries no release
    // record — "a package somebody maintains rather than one that was
    // vendored" — and this fixture root is exactly that case. The move is the
    // remedy that verb names, and it moves out of `.headwater/packages/` entirely
    // because the refusal is by declared package name and not by directory
    // name. The restore leaves the tree the later assertions read byte for
    // byte what it was.
    let maintained = root.at.join(".headwater/packages/headwater-standard");
    let aside = root.at.join("maintained-source");
    std::fs::rename(&maintained, &aside).expect("the maintained source moves aside");
    let vendored = root.run(&[
        "taxonomy",
        "vendor",
        root.released("1.0.0").to_str().expect("utf-8"),
        "--expect",
        &digest,
    ]);
    assert_eq!(vendored.code, Some(0), "the check passes: {vendored:?}");
    assert!(
        root.read(".headwater/taxonomy.yml")
            .contains(&format!("  digest: {digest}\n")),
        "and it wrote the pin: {}",
        root.read(".headwater/taxonomy.yml")
    );
    std::fs::remove_dir_all(&maintained).expect("the vendored artifact goes");
    std::fs::rename(&aside, &maintained).expect("the maintained source comes back");

    let after = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(after.code, Some(0), "{after:?}");
    assert!(
        !after.out.contains("pins no digest"),
        "the run has a pin now: {after:?}"
    );
    let lock =
        std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert!(
        lock.contains(&digest),
        "and a later run of this verb records the migration, which is what the remedy \
         promises: {lock}"
    );
}

/// The lock `--apply` leaves is one `headwater infer --write` can add to.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) makes `taxonomy migrate` the first verb of an upgrade and `infer` the
/// verb that records what the upgrade broke as debt. Between them stands
/// [`merged`](../src/adoption.rs), which refuses an adoption block that declares no
/// `tasks` key, because a payload written over an authored block would discard
/// an owner, an expiry and every pair. The block `--apply` writes is generated
/// rather than authored, and it declared `from` and `to` and nothing else, so
/// the second verb refused the first verb's own output on every adopter's first
/// migration, whatever the change class.
///
/// The class here is the one that has no other route: a facet that became
/// required, which no step of the migration vocabulary reaches. `infer` derives
/// the pair set from the corpus, `check` then reports it as migration-pending,
/// and that path is the whole of what an adopter gets for this class.
#[test]
fn an_apply_leaves_an_adoption_block_that_infer_can_add_to() {
    let root = Root::new("apply-then-infer");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&FACET, Some(&inert_payload()));
    root.in_bundle("decision-record", &REQUIRES_AUDIENCE);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let written = root.read(".headwater/taxonomy.lock");
    assert!(
        written.contains("adoption:") && written.contains("  to: 2.0.0\n"),
        "the run wrote the migration state: {written}"
    );
    assert!(
        written.contains("  tasks: []\n"),
        "and it wrote the empty standing list the next verb adds to: {written}"
    );

    // The corpus now takes 2.0.0. `taxonomy migrate` moves no pin, so the two
    // lines a real adopter runs after it are here: the version they take, and
    // the resolve that puts it in the lock.
    root.takes("2.0.0");

    // Every reader of the block, and not `infer` alone. `taxonomy resolve`
    // carried it through above, which is what `takes` asserts, and the check
    // layer reads it as the adoption inventory. An empty sequence is zero
    // tasks holding zero pairs, which is what the block says.
    let checked = root.run(&["check", "--now", "2026-08-01"]);
    assert!(
        checked.out.contains("0 pairs open"),
        "the check layer reads the block as an empty inventory: {checked:?}"
    );

    let inferred = root.run(&[
        "infer",
        "--owner",
        "tester",
        "--until",
        "2026-12-06",
        "--now",
        "2026-08-01",
        "--write",
    ]);
    assert_eq!(
        inferred.code,
        Some(0),
        "the verb distribution and federation names next can add to the block --apply left: {inferred:?}"
    );
    let lock = root.read(".headwater/taxonomy.lock");
    assert!(
        lock.contains("owner: tester"),
        "the pairs this run derived are in the lock: {lock}"
    );
    assert!(
        lock.contains("rule: facet.required.missing"),
        "and the rule they are held under is the one the upgrade broke: {lock}"
    );
}

/// A lock already carrying a `tasks`-less block is repaired rather than left.
///
/// The state an adopter is in who ran `--apply` under an engine that wrote no
/// `tasks` key: the block is there, it holds `from`, `to` and whatever else a
/// person put beside them, and `infer --write` refuses it. The next `--apply`
/// adds the empty sequence, and every other entry of the block survives —
/// including a key this engine knows nothing about, which is what [`migrated`]
/// carries entries through for.
///
/// A block with a standing task list is a different case and is untouched by
/// this: `apply_carries_a_standing_task_list_through` is that one.
#[test]
fn an_apply_repairs_a_block_that_declares_no_tasks() {
    let root = Root::new("repairs-a-tasks-less-block");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let lock = root.at.join(".headwater/taxonomy.lock");
    let before = std::fs::read_to_string(&lock).expect("the lock reads");
    assert!(
        !before.contains("\nadoption:\n"),
        "the fixture declares none to start with"
    );
    std::fs::write(
        &lock,
        before.replacen(
            "\n# The resolved taxonomy",
            "\nadoption:\n  note: a key this engine does not read\n\n# The resolved taxonomy",
            1,
        ),
    )
    .expect("the lock writes");

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let after = std::fs::read_to_string(&lock).expect("the lock reads");
    assert!(
        after.contains("  tasks: []\n"),
        "the run added the empty sequence the next verb adds to: {after}"
    );
    assert!(
        after.contains("  note: \"a key this engine does not read\"\n"),
        "and it carried the key it does not read through: {after}"
    );
}

/// A standing task list is carried through and never rewritten.
///
/// The other side of the case above, and the one the guard exists for. A block
/// that already declares `tasks` gets `from` and `to` replaced and its list
/// left exactly as it was loaded.
#[test]
fn apply_carries_a_standing_task_list_through() {
    let root = Root::new("carries-a-standing-list");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let lock = root.at.join(".headwater/taxonomy.lock");
    let before = std::fs::read_to_string(&lock).expect("the lock reads");
    let standing = "\nadoption:\n  tasks:\n    - id: AD-1\n      owner: a person\n      until: \
                    2027-01-01\n      pairs: []\n\n# The resolved taxonomy";
    std::fs::write(
        &lock,
        before.replacen("\n# The resolved taxonomy", standing, 1),
    )
    .expect("the lock writes");

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let after = std::fs::read_to_string(&lock).expect("the lock reads");
    assert!(
        after.contains(
            "  tasks:\n    - id: AD-1\n      owner: \"a person\"\n      until: 2027-01-01\n"
        ),
        "the standing task is exactly what it was: {after}"
    );
    assert!(
        !after.contains("tasks: []"),
        "and nothing wrote an empty list over it: {after}"
    );
}

/// The closing sentence of a diff names a route the adopter can take.
///
/// "[The taxonomy model](../../../../docs/spec/taxonomy-model.md) makes a major version ship one" is true of every break a step can
/// express, and it is an instruction to write a file the format cannot hold
/// where the break is a facet that became required. So the sentence forks on
/// what broke: a break every rule of which is `facet.required.missing` names
/// `infer --write`, and every other break keeps the sentence [the taxonomy model](../../../../docs/spec/taxonomy-model.md) states.
#[test]
fn a_break_no_step_reaches_names_infer_rather_than_a_payload() {
    let root = Root::new("no-step-reaches-it");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&FACET, None);
    root.in_bundle("decision-record", &REQUIRES_AUDIENCE);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(
            "the artifact ships no migration payload for 1.0.0 to 2.0.0, and 3 \
                          documents stopped validating. No step can express this break"
        ),
        "the sentence names what cannot be written: {ran:?}"
    );
    assert!(
        ran.out.contains(
            "`headwater infer --owner <name> --write` records the breakage as adoption \
                      debt, and `headwater check` then reports it as migration-pending"
        ),
        "and it names the route that is reachable: {ran:?}"
    );
    assert!(
        !ran.out
            .contains("The taxonomy model makes a major version ship one"),
        "and it does not also ask for the file it just said cannot be written: {ran:?}"
    );
}

/// And the sentence a break a step *can* express still gets.
///
/// The paired half of the case above. `CANDIDATE` moves three lifecycle values,
/// which is exactly what a `facet_value` step is for, so an artifact that
/// shipped no payload for it is a publisher who owes one.
#[test]
fn a_break_a_step_reaches_still_asks_for_a_payload() {
    let root = Root::new("a-step-reaches-it");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(
            "The taxonomy model makes a major version ship one, unless it only turns a default on"
        ),
        "a break the vocabulary reaches is a payload the publisher owes: {ran:?}"
    );
    assert!(
        !ran.out.contains("No step can express this break"),
        "and the other sentence is not printed beside it: {ran:?}"
    );
}

/// And the half of the fork that answers on an *empty* rule set.
///
/// The two cases above both move a rule, so both of them exercise the `all()`
/// half of the guard and neither reaches the emptiness half. A rename of a kind
/// is the break that answers the empty set: `classification` is keyed by a
/// document path and names no rule, so the rules a payload is accounted against
/// are deliberately empty for it. `all()` answers `true` on an empty set, so
/// without the emptiness half of the guard this run tells a publisher that no
/// step reaches a break `kind` is one of the three subjects for.
///
/// The candidate is [`KIND`] with no payload, and [`Root::without`] takes the
/// house language regime off the kind first, for the reason
/// [`a_kind_step_is_accounted_against_classification`] states: the isolation of
/// the two dimensions is built here rather than assumed.
#[test]
fn a_classification_only_break_still_asks_for_a_payload() {
    let root = Root::new("classification-only-break");
    root.without("  kinds.decision.language:            ste_house\n");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&KIND, None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.dimension("classification"),
        "BROKEN, 3 of them",
        "the break is the rename: {ran:?}"
    );
    assert_eq!(
        ran.dimension("instance_validity"),
        "preserved",
        "and no rule moved, or the empty set this case is about is not empty: {ran:?}"
    );
    assert!(
        ran.out.contains(
            "the artifact ships no migration payload for 1.0.0 to 2.0.0, and 3 documents \
             stopped validating. The taxonomy model makes a major version ship one"
        ),
        "a kind step reaches this break, so the publisher owes the file: {ran:?}"
    );
    assert!(
        !ran.out.contains("No step can express this break"),
        "and nothing tells the publisher the vocabulary cannot reach a rename of a kind: {ran:?}"
    );
}

/// An artifact with no payload for this transition is a refusal rather than a
/// run that migrated nothing and said it was done.
#[test]
fn an_artifact_with_no_payload_for_the_transition_is_refused() {
    let root = Root::new("no-payload");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("the artifact ships no migration payload for 1.0.0 to 2.0.0"),
        "{ran:?}"
    );
    assert!(
        ran.err
            .contains("makes a major version ship one, unless it only turns a default on"),
        "and it names the one major that ships none: {ran:?}"
    );
    assert!(
        !ran.err.contains("headwater --help"),
        "the artifact is this repository's package and it ships no payload for the transition. \
         No command line reads a payload that is not there:\n{}",
        ran.err
    );
}

// ---------------------------------------------------------------------------
// The overlay address: the subject that names no document, and the state that
// nothing reported before it.
// ---------------------------------------------------------------------------

/// The case this whole issue is about, and the one that was silent.
///
/// A candidate renames a kind. This repository's overlay writes into that kind
/// at an address the new base no longer declares — and the `add` puts the kind
/// back. Every phase downstream reads a `kinds.specification` that no taxonomy
/// declares: the candidate resolves, `classification` reports nothing, and
/// before this measurement `addressability` said `preserved`.
///
/// The resolution assertion is deliberately the loose half. A candidate that
/// failed to resolve would satisfy no reading of this case at all, and the
/// dimension below it is where this case fails.
#[test]
fn an_add_over_a_path_the_new_base_dropped_is_named_with_the_entry_that_makes_it() {
    let root = Root::new("resurrection-is-named");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&address(), None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(
        ran.code,
        Some(0),
        "the candidate resolves, which is what makes the state quiet: {ran:?}"
    );
    assert_eq!(
        ran.dimension("addressability"),
        "BROKEN, 1 of them",
        "{ran:?}"
    );
    for line in [
        "add.kinds.specification.identifier in .headwater/overlay.yml",
        "makes `kinds.specification` rather than reaching into it",
        "an address into `kinds.specification`, which the taxonomy under it declared",
    ] {
        assert!(
            ran.out.contains(line),
            "the report states `{line}`: {ran:?}"
        );
    }
    assert!(
        ran.out.contains("this change requires a major version"),
        "the taxonomy model: any dimension broken forces a major: {ran:?}"
    );
}

/// The direction that keeps the case above from passing against any reading.
///
/// The same overlay entry, the same corpus, and a candidate that renames
/// nothing the entry addresses. The address still reaches the declaration it
/// was written against, and the dimension says so.
#[test]
fn an_overlay_address_the_new_base_still_declares_is_preserved() {
    let root = Root::new("address-still-reaches");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(None);
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.dimension("addressability"),
        "preserved",
        "the candidate moves three facet values and no address: {ran:?}"
    );
    assert_eq!(
        ran.dimension("instance_validity"),
        "BROKEN, 3 failed / 6 skipped",
        "and the run did measure something, or this case proves nothing: {ran:?}"
    );
}

/// A step over an address, accounted the way a step over a value is.
///
/// The reach line is the assertion. It counts entries of the overlay and not
/// documents of the corpus, and the noun is what says the subject reached a
/// file that no census walks.
#[test]
fn a_step_over_an_address_reports_the_overlay_entries_it_reaches() {
    let root = Root::new("address-step-reports");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&address(), Some(&addresses()));
    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(0), "{published:?}");

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for line in [
        "overlay_address kinds.specification",
        "mechanical, and it becomes `kinds.norm`",
        "remedies addressability",
        "1 entry of this repository's overlay is addressed at or under it",
    ] {
        assert!(
            ran.out.contains(line),
            "the report states `{line}`: {ran:?}"
        );
    }
}

/// A publisher that ships a step over an address it did not move.
///
/// The half of the payload check the publisher can make. `kinds.decision` is
/// still declared in the taxonomy being published, so a step that re-addresses
/// overlays away from it renames something that did not move, and the digest is
/// never taken.
#[test]
fn a_step_over_an_address_the_new_taxonomy_still_declares_stops_the_publish() {
    let root = Root::new("address-source-stands");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload = addresses().replacen(
        "    from: kinds.specification\n    to: [kinds.norm]",
        "    from: kinds.decision\n    to: [kinds.norm]",
        1,
    );
    root.candidate_of(&address(), Some(&payload));

    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(1), "{published:?}");
    assert!(
        published
            .err
            .contains("the taxonomy this publishes still declares that overlay_address"),
        "{published:?}"
    );
}

/// A `from` that is not an address at all.
///
/// The step is refused when the payload is read, before anything decides
/// whether it is mechanical, so no writer ever meets an address it cannot
/// parse.
#[test]
fn a_step_over_something_that_is_not_an_address_is_refused_when_the_payload_is_read() {
    let root = Root::new("address-unparseable");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload =
        addresses().replacen("from: kinds.specification", "from: kinds..specification", 1);
    root.candidate_of(&address(), Some(&payload));

    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(1), "{published:?}");
    assert!(
        published
            .err
            .contains("is not an address into a taxonomy, and an `overlay_address` step moves one"),
        "{published:?}"
    );
}

/// `--apply` over both subjects, and the write set that holds them together.
///
/// One step writes a document of the corpus and one writes the overlay beside
/// it. The assertion is on the bytes of both files, because a run that wrote
/// the document and reported the overlay would print the same two lines.
#[test]
fn apply_rewrites_the_overlay_address_beside_the_document() {
    let root = Root::new("address-apply");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&address(), Some(&addresses()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    assert!(
        root.read(".headwater/overlay.yml")
            .contains("kinds.specification.identifier: {scheme: spec_id}"),
        "the entry is the one the fixture added"
    );

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("wrote 2 values in 3 files"), "{ran:?}");
    assert!(
        ran.out.contains(
            ".headwater/overlay.yml  add.kinds.specification.identifier  becomes \
                      `kinds.norm.identifier`"
        ),
        "{ran:?}"
    );

    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.contains("kinds.norm.identifier: {scheme: spec_id}"),
        "the address moved and the value beside it did not: {overlay}"
    );
    assert!(
        !overlay.contains("kinds.specification"),
        "no old address survives: {overlay}"
    );
    assert!(
        overlay.contains("kinds.decision_register.identifier:"),
        "an address the step does not reach is untouched: {overlay}"
    );
    assert!(
        root.read("docs/decisions/0003-the-document-still-being-written.md")
            .contains("status: outline"),
        "the document half of the same write set landed"
    );
}

/// The same step over an overlay that is a block of the declaration (#2731).
///
/// The declaration is the file the step writes. One key of the block moves, and
/// every other byte of the file is the byte it was.
#[test]
fn apply_rewrites_the_address_in_a_block_of_the_declaration() {
    let root = Root::new("address-apply-block");
    root.addresses(ENTRY);
    crate::overlay_block::into_a_block(&root.at);
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&address(), Some(&addresses()));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    let before = root.read(".headwater/taxonomy.yml");
    let was = "\n      kinds.specification.identifier: {scheme: spec_id}\n";
    assert_eq!(before.matches(was).count(), 1, "the entry is in the block");

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("wrote 2 values in 3 files"), "{ran:?}");
    assert!(
        ran.out.contains(
            ".headwater/taxonomy.yml  add.kinds.specification.identifier  becomes \
                      `kinds.norm.identifier`"
        ),
        "{ran:?}"
    );
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before.replacen(was, "\n      kinds.norm.identifier: {scheme: spec_id}\n", 1)
    );
    assert!(!root.at.join(".headwater/overlay.yml").exists());
}

/// The property #186 built, over a set that holds an overlay and a document.
///
/// The overlay is read-only. `headwater_scaffold::tree::Reserved` opens every
/// target before a byte is written, so the run refuses there — and the
/// assertion is on the *document*, which a writer that took the corpus first
/// would already have written.
#[test]
fn an_unwritable_overlay_leaves_the_document_beside_it_untouched() {
    let root = Root::new("address-apply-refuses");
    root.addresses(ENTRY);
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&address(), Some(&addresses()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let document = root.read("docs/decisions/0003-the-document-still-being-written.md");
    let overlay = root.read(".headwater/overlay.yml");
    root.read_only(".headwater/overlay.yml");

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("a file of this migration cannot be written, so none was"),
        "{ran:?}"
    );
    assert!(ran.err.contains(".headwater/overlay.yml"), "{ran:?}");
    assert_eq!(
        root.read("docs/decisions/0003-the-document-still-being-written.md"),
        document,
        "the document is in the same write set as the overlay, so neither moved"
    );
    assert_eq!(root.read(".headwater/overlay.yml"), overlay);
}

// ---------------------------------------------------------------------------
// Which taxonomy the *source* half of a step is held against, for a consumer.
// ---------------------------------------------------------------------------

/// The one document of these cases that takes a kind only a bundle declares.
///
/// `doc_type` is the discriminator of `shelves.spec_series`, so the kind sits
/// in a front-matter key and a mechanical `kind` step rewrites it. Every
/// sentence of the body is one line and carries no contraction, so the house
/// language regime the copied overlay binds to this kind reports nothing.
const REGISTER: &str = "---\nid: HW-REG-the-register\ntitle: The register of settled \
                        decisions\nstatus: current\nstatus_since: 2026-08-01\nlast_verified: \
                        2026-08-01\nsummary: The one document of this scratch corpus that \
                        records what the corpus settled.\ndoc_type: \
                        decision_register\nsequence: 9\nprovenance:\n  warrant: asserted\n  \
                        agency: model\n  evidence_basis: unevidenced\n---\n\n# 9 — The register \
                        of settled decisions\n\nThis document takes its kind from the `doc_type` \
                        key above.\n\nA bundle of the package declares that kind, and the base \
                        package declares no such kind.\n";

/// The line a report prints for a step whose source the artifact still declares
/// for this repository.
const STANDS: &str = "the taxonomy this artifact gives this repository still declares the old \
                      value, so this step does not complete here";

/// The line a report prints for a step that really did move and reached nothing.
const NO_OP: &str = "no document of this corpus carries the old value, so this step is a no-op \
                     here";

/// The state [#388](https://github.com/headwater-ai/headwater/issues/388) is
/// about: a step the publisher may ship and this consumer must not apply.
///
/// The bundle is left declaring `decision_register` and the payload says it
/// became `specification`, which
/// [`a_source_only_a_bundle_declares_is_not_the_publishers_to_refuse`] measures
/// as a publish this end may not refuse. This repository selects that bundle,
/// so the taxonomy the artifact gives it still declares the old value: the step
/// did not happen here. Before this case the report said only that no document
/// of the corpus carried the value, which is true of the corpus and silent
/// about the step.
///
/// The absent line is asserted beside two present ones, so the case cannot pass
/// on a report that never reached the step, on a payload nothing selected, or
/// on a run that failed.
#[test]
fn a_step_whose_source_this_selection_still_declares_is_reported_by_diff() {
    let root = Root::new("bundle-source-stands-diff");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&[], Some(&register_payload("specification")));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("kind decision_register"),
        "the report reached the step: {ran:?}"
    );
    assert!(
        ran.out.contains("remedies classification"),
        "the report accounted the step: {ran:?}"
    );
    assert!(ran.out.contains(STANDS), "{ran:?}");
    assert!(
        !ran.out.contains(NO_OP),
        "the no-op sentence is what this state was being told as: {ran:?}"
    );
}

/// The same payload subject, the same selection, and a rename the artifact
/// really performed.
///
/// One edit apart from the case above: the bundle moves the kind too, so the
/// taxonomy this repository would take declares no `decision_register` and the
/// step did happen here. This is the direction that must keep its old sentence,
/// and without it the case above is satisfied by printing the new sentence over
/// every step.
///
/// The issue asked for "a root that selects no bundle" here. This fixture has
/// none: its overlay founds five kinds under the shelves of `design-spec`, so
/// dropping the bundle leaves twelve validation refusals and dropping every
/// bundle leaves an identifier scheme with no pattern. One bundle edit reaches
/// the same opposite direction and needs no second consumer declaration.
#[test]
fn a_step_whose_source_this_selection_no_longer_declares_keeps_its_sentence() {
    let root = Root::new("bundle-source-moved-diff");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.in_bundle("design-spec", &BUNDLE_KIND);
    root.candidate_of(&[], Some(&register_payload("ruling_register")));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.diff("2.0.0");
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("kind decision_register"),
        "the report reached the step: {ran:?}"
    );
    assert!(ran.out.contains(NO_OP), "{ran:?}");
    assert!(
        !ran.out.contains(STANDS),
        "the source moved for this selection: {ran:?}"
    );
}

/// The write the condition stops, measured against the bytes of a document.
///
/// The corpus carries one document that takes the bundle-declared kind, so the
/// step is mechanical and reaches a front-matter key. `--apply` counted it
/// mechanical, rewrote the key, moved the lock's `adoption` block and exited 0,
/// which is a corpus typed `specification` under a taxonomy that declares
/// `decision_register` and no `specification` on that shelf. The refusal is the
/// whole run rather than the one step, because a payload half of which does not
/// apply here leaves the corpus in neither version.
#[test]
fn an_apply_refuses_a_step_whose_source_this_selection_still_declares() {
    let root = Root::new("bundle-source-stands-apply");
    let path = root.register();
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&[], Some(&register_payload("specification")));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let before = root.read(path);
    assert!(
        before.contains("doc_type: decision_register"),
        "the document takes the bundle-declared kind"
    );

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.out.contains("kind decision_register"),
        "the run reached the step: {ran:?}"
    );
    assert!(ran.out.contains(STANDS), "{ran:?}");
    assert!(
        ran.err.contains("would rewrite"),
        "the refusal says what it stopped: {ran:?}"
    );
    assert_eq!(root.read(path), before, "no byte of the document moved");
    assert!(
        !root.read(".headwater/taxonomy.lock").contains("adoption:"),
        "a refused run records no migration: {ran:?}"
    );
}

/// The same document, the same subject, and the rename the artifact performed.
///
/// This is the anchor that the refusal above is a condition rather than a
/// blanket. The bundle moves the kind, so the step did happen for this
/// selection, and `--apply` writes the one key it names.
#[test]
fn an_apply_writes_a_bundle_declared_kind_the_artifact_really_moved() {
    let root = Root::new("bundle-source-moved-apply");
    let path = root.register();
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.in_bundle("design-spec", &BUNDLE_KIND);
    root.candidate_of(&[], Some(&register_payload("ruling_register")));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.migrate("2.0.0", &["--apply"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        root.read(path).contains("doc_type: ruling_register"),
        "the step wrote the one key it names: {ran:?}"
    );
    assert!(
        !ran.out.contains(STANDS),
        "the source moved for this selection: {ran:?}"
    );
}

/// A migration that is not forward, and the ordinary one beside it.
///
/// The lock header sits outside the digest `headwater_lock::read` verifies, so
/// a header that already names the artifact's own version reads clean and used
/// to reach payload selection. What it met there was the no-payload arm, whose
/// sentence accuses the publisher of shipping a non-conformant artifact and
/// offers `taxonomy diff`, which reports every dimension preserved, and
/// `headwater infer --owner <name> --write`, which records adoption debt in the
/// consumer's own lock for a break that does not exist. Every population of
/// that sentence is consumer-side
/// ([#649](https://github.com/headwater-ai/headwater/issues/649)).
///
/// The two negative assertions are the case. A regression to the old sentence
/// fails on them and on nothing else, because the old sentence also exits 1.
#[test]
fn a_lock_already_on_the_artifacts_version_is_refused() {
    let root = Root::new("lock-already-on-the-version");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    root.heads("2.0.0");

    for flags in [&[][..], &["--apply"][..]] {
        let ran = root.migrate("2.0.0", flags);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(
            ran.err.contains("the lock already takes 2.0.0"),
            "the refusal names the lock and the version it holds: {ran:?}"
        );
        assert!(
            ran.err.contains("no earlier version to migrate from"),
            "and says what that leaves this run nothing to do: {ran:?}"
        );
        assert!(
            !ran.err
                .contains("The taxonomy model makes a major version ship one"),
            "the publisher shipped a sound artifact: {ran:?}"
        );
        assert!(
            !ran.err.contains("headwater infer"),
            "and no remedy records debt for a break that does not exist: {ran:?}"
        );
    }
}

/// Put the candidate at `version` with `from` and `to` as the ranges of its
/// payload, and publish it under that name.
fn publish_revision(root: &Root, version: &str, from: &str, to: &str) -> Ran {
    let package = root.at.join(".headwater/packages/headwater-standard");
    for name in ["taxonomy.yml", "package.yml"] {
        let at = package.join(name);
        let text = std::fs::read_to_string(&at).expect("the source reads");
        let line = text
            .lines()
            .find(|line| line.starts_with("version: "))
            .expect("it states a version")
            .to_string();
        std::fs::write(&at, text.replacen(&line, &format!("version: {version}"), 1))
            .expect("the source writes");
    }
    let text = payload();
    for range in ["from: \">=1 <2\"", "to: \">=2 <3\""] {
        assert!(text.contains(range), "the fixture payload states `{range}`");
    }
    std::fs::write(
        package.join("migrations/1-to-2.yml"),
        text.replace("from: \">=1 <2\"", &format!("from: \"{from}\""))
            .replace("to: \">=2 <3\"", &format!("to: \"{to}\"")),
    )
    .expect("the payload writes");
    root.publish(version)
}

/// Two revisions of one upstream release, `2.0.0-acme.1` and `2.0.0-acme.2`,
/// and the migration between them (#2371, HW-DR-0157).
///
/// The two have the same three numbers. An order over the numbers alone reads
/// them as one version: `migrate` then says the lock already takes the second,
/// and no payload is ever selected. Nothing else in the run goes wrong, so this
/// case and its reverse are what hold the order.
#[test]
fn a_migration_runs_between_two_pre_releases_of_one_release_and_only_forward() {
    let root = Root::new("pre-release-forward");
    root.candidate(Some(&payload()));
    let (first, second) = ("2.0.0-acme.1", "2.0.0-acme.2");
    let published = publish_revision(&root, second, "=2.0.0-acme.1", "=2.0.0-acme.2");
    assert_eq!(published.code, Some(0), "{published:?}");
    root.heads(first);

    let ran = root.migrate(second, &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("from 2.0.0-acme.1 to 2.0.0-acme.2"),
        "{ran:?}"
    );
    assert!(ran.out.contains("1-to-2.yml"), "{ran:?}");
    let measured = root.diff(second);
    assert_eq!(measured.code, Some(0), "{measured:?}");
    assert!(measured.out.contains("1-to-2.yml"), "{measured:?}");
    assert!(!measured.out.contains("was not selected"), "{measured:?}");
    let applied = root.migrate(second, &["--apply"]);
    assert_eq!(applied.code, Some(0), "{applied:?}");

    // The reverse pair: the lock holds the later revision.
    let root = Root::new("pre-release-reverse");
    root.candidate(Some(&payload()));
    let published = publish_revision(&root, first, "=2.0.0-acme.2", "=2.0.0-acme.1");
    assert_eq!(published.code, Some(0), "{published:?}");
    root.heads(second);
    let ran = root.migrate(first, &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("the lock takes 2.0.0-acme.2 and this artifact publishes 2.0.0-acme.1"),
        "{ran:?}"
    );
    assert!(ran.err.contains("runs forward only"), "{ran:?}");
}

/// Three places read a payload range against a pre-release that the range does
/// not name, and each says why it was passed over: `publish`, `migrate` and
/// `diff` in its text and in its document.
#[test]
fn a_payload_range_that_passes_over_a_pre_release_says_so() {
    const WHY: &str = "names a pre-release of the same three numbers";
    let root = Root::new("pre-release-passed-over");
    root.candidate(Some(&payload()));
    let refused = publish_revision(&root, "2.1.0-acme.1", ">=1 <2", ">=2 <3");
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(
        refused.err.contains("this publishes 2.1.0-acme.1"),
        "{refused:?}"
    );
    assert!(refused.err.contains(WHY), "{refused:?}");
    assert!(refused.err.contains("Write `=2.1.0-acme.1`"), "{refused:?}");

    let published = publish_revision(&root, "2.0.0", ">=1 <2", ">=2 <3");
    assert_eq!(published.code, Some(0), "{published:?}");
    root.heads("1.5.0-acme.1");
    let ran = root.migrate("2.0.0", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("no migration payload for 1.5.0-acme.1 to 2.0.0"),
        "{ran:?}"
    );
    assert!(
        ran.err
            .contains("1-to-2.yml was not selected: its `from` range does not take 1.5.0-acme.1"),
        "{ran:?}"
    );
    assert!(ran.err.contains(WHY), "{ran:?}");

    let ran = root.diff("2.0.0");
    assert!(
        ran.out
            .contains("was not selected: its `from` range does not take 1.5.0-acme.1"),
        "{ran:?}"
    );
    assert!(ran.out.contains(WHY), "{ran:?}");
    let at = root.released("2.0.0");
    let ran = root.run(&[
        "taxonomy",
        "diff",
        at.to_str().expect("utf-8"),
        "--json",
        "--now",
        "2026-08-01",
    ]);
    let (_, member) = ran
        .out
        .split_once("\"passed_over_ranges\"")
        .unwrap_or_else(|| panic!("the document carries the member: {ran:?}"));
    let (member, _) = member
        .split_once("\"missing_payload\"")
        .expect("the next member follows");
    assert!(member.contains("1-to-2.yml"), "{member}");
    assert!(member.contains(WHY), "{member}");
}

/// A payload range is read whole at publish, so a comparator this engine cannot
/// read is refused wherever it stands (#2396). In `from`, `>=1` does not hold at
/// 0.0.0 and `<2` does not hold at 2.0.0, so before the range was read whole
/// neither reader reached `~banana` and the release published.
#[test]
fn a_payload_range_with_an_unreadable_comparator_is_refused_at_publish() {
    for (case, from, to) in [
        ("from", ">=1 <2 ~banana", ">=2 <3"),
        ("to", ">=1 <2", ">=2 <3 ~banana"),
    ] {
        let root = Root::new(&format!("unreadable-payload-{case}"));
        root.candidate(Some(&payload()));
        let refused = publish_revision(&root, "2.0.0", from, to);
        assert_eq!(refused.code, Some(1), "{case}: {refused:?}");
        assert!(refused.err.contains("~banana"), "{case}: {refused:?}");
        assert!(refused.err.contains("1-to-2.yml"), "{case}: {refused:?}");
    }
}

/// A version the engine cannot order is refused for the version, and not for a
/// payload range that it could not be compared with (#2396). Before, the
/// refusal came from the payload reader and blamed the payload's range.
#[test]
fn an_unorderable_version_with_a_payload_is_refused_for_the_version() {
    let root = Root::new("unorderable-with-payload");
    root.candidate(Some(&payload()));
    let refused = publish_revision(&root, "banana", ">=1 <2", ">=2 <3");
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(refused.err.contains("`version: banana`"), "{refused:?}");
    assert!(refused.err.contains("package.yml"), "{refused:?}");
    assert!(
        refused.err.contains("no range can select it"),
        "{refused:?}"
    );
    assert!(!refused.err.contains("1-to-2.yml"), "{refused:?}");
}

/// Two builds of one version have no order, so no migration runs between them
/// and the refusal does not say the lock already takes the second.
#[test]
fn a_migration_between_two_builds_of_one_version_is_refused_for_what_it_is() {
    let root = Root::new("two-builds");
    root.candidate(Some(&payload()));
    let published = publish_revision(&root, "2.0.0+acme.2", ">=1 <2", ">=2 <3");
    assert_eq!(published.code, Some(0), "{published:?}");
    root.heads("2.0.0+acme.1");
    let ran = root.migrate("2.0.0+acme.2", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("the two differ only in build metadata"),
        "{ran:?}"
    );
    assert!(!ran.err.contains("the lock already takes"), "{ran:?}");
}

/// The ordinary correct upgrade, unchanged.
///
/// This case exists to be broken by the wrong fix rather than by a regression.
/// The refusal above is about the version pair alone, and any currency check
/// reached for in its place — `Lock::moved`, a `resolve --check`, a re-hash of
/// `sources[]` — refuses this run too. `taxonomy resolve --check` exits 1 on
/// **every** correct `taxonomy migrate`, because `migrate` is by construction
/// run in a tree where the vendored candidate has already replaced the source
/// the lock was built from. So a currency gate turns this case red, which is
/// the whole reason it is written down.
#[test]
fn the_ordinary_upgrade_is_not_refused() {
    let root = Root::new("ordinary-upgrade-still-runs");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let ran = root.migrate("2.0.0", &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("from 1.0.0 to 2.0.0"),
        "the report still names the pair it read off the lock: {ran:?}"
    );
    assert!(
        ran.out.contains("1-to-2.yml"),
        "and the payload it selected: {ran:?}"
    );
}

/// An artifact below the version the lock names.
///
/// One arm and one sentence away from the case above it, and it reaches the
/// guard by the other side of the same comparison. A payload runs forward, so
/// there is nothing here for `covers` to select and no report to print.
#[test]
fn an_artifact_below_the_locked_version_is_refused() {
    let root = Root::new("artifact-below-the-lock");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    root.heads("3.0.0");

    let ran = root.migrate("2.0.0", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("the lock takes 3.0.0 and this artifact publishes 2.0.0"),
        "the refusal names both sides: {ran:?}"
    );
    assert!(
        ran.err.contains("runs forward only"),
        "and why that is not a migration: {ran:?}"
    );
    assert!(!ran.err.contains("headwater infer"), "{ran:?}");
}

/// Repoint `contents.bundles` in a scratch copy of the authored manifest.
///
/// The scalar is relative to the package directory, and
/// [`package::PACKAGES`] put that directory one level deeper in #792. The
/// prefix is computed from the constant rather than written out, so a root
/// that moves again moves this with it. `taxonomy publish` rewrites this same
/// scalar on every artifact it writes, so a fixture that does it here is not
/// inventing a mechanism.
fn repoint_bundles(package: &std::path::Path) {
    let manifest = package.join(headwater_resolve::package::MANIFEST);
    let text = std::fs::read_to_string(&manifest).expect("the scratch manifest reads");
    let from = "  bundles: ../../docs/taxonomies";
    assert!(text.contains(from), "the authored manifest states `{from}`");
    std::fs::write(&manifest, text.replace(from, &bundles_line()))
        .expect("the scratch manifest writes");
}

/// The `contents.bundles` line a scratch manifest carries once
/// [`repoint_bundles`] has run.
fn bundles_line() -> String {
    let up = "../".repeat(headwater_resolve::package::PACKAGES.split('/').count() + 1);
    format!("  bundles: {up}docs/taxonomies")
}

/// The payload headwater/standard ships for the 4.x to 6.x upgrade, in the
/// authored source and in the vendored copy, migrates to the 6.x line and from
/// the 4.x line, and to nothing wider (HW-DR-0117, HW-DR-0203).
///
/// `taxonomy publish` refuses a `to` range that the artifact's own version does
/// not answer to, so a range left at `>=5 <6` is refused at the next publish.
/// A range widened to `>=6` publishes and is wrong: a consumer on a 7.x release
/// would select a 4-to-6 payload for an upgrade it does not describe. Nothing
/// held that half until this case, and the version check alone cannot.
#[test]
fn the_shipped_four_to_six_payload_migrates_to_the_six_line_alone() {
    use headwater_resolve::release::satisfies;
    let root = repository();
    let mut seen = Vec::new();
    for at in [
        "taxonomy-source/headwater-standard",
        ".headwater/packages/headwater-standard",
    ] {
        let path = root.join(at).join("migrations/4-to-6.yml");
        let text = std::fs::read_to_string(&path).expect("the shipped payload reads");
        let payload = headwater_resolve::migration::read(&text, "migrations/4-to-6.yml")
            .unwrap_or_else(|refused| panic!("{at}: the payload reads: {refused:?}"));
        let manifest =
            std::fs::read_to_string(root.join(at).join("package.yml")).expect("the manifest reads");
        let version = manifest
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .expect("the manifest states a version")
            .trim()
            .to_string();
        let admits = |range: &str, v: &str| satisfies(range, v).expect("the range reads");
        assert!(
            admits(&payload.to, &version),
            "{at}: `to` admits the version it ships with, {version}"
        );
        assert!(
            !admits(&payload.from, &version),
            "{at}: `from` does not admit {version}"
        );
        for v in ["6.0.0", "6.9.9"] {
            assert!(admits(&payload.to, v), "{at}: `to` admits {v}");
        }
        for v in ["4.9.9", "5.13.1", "7.0.0"] {
            assert!(
                !admits(&payload.to, v),
                "{at}: `to` admits no {v}, which this payload does not reach"
            );
        }
        for v in ["4.0.0", "4.9.9"] {
            assert!(admits(&payload.from, v), "{at}: `from` admits {v}");
        }
        for v in ["3.9.9", "5.0.0", "5.13.1"] {
            assert!(!admits(&payload.from, v), "{at}: `from` admits no {v}");
        }
        seen.push((payload.from, payload.to));
    }
    assert_eq!(
        seen[0], seen[1],
        "the vendored copy states the source's ranges"
    );
}

/// One parsed JSON document of a run.
fn document_of(ran: &Ran) -> headwater_yaml::Value {
    headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("one JSON document: {errors:?}\n{ran:?}"))
        .value
}

/// One member of a JSON object, which every case below reads with.
fn member(value: &headwater_yaml::Value, key: &str) -> headwater_yaml::Value {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .unwrap_or_else(|| panic!("`{key}` is a member: {value:?}"))
        .value
        .clone()
}

/// One JSON scalar as the text it holds.
fn word(value: &headwater_yaml::Value) -> String {
    headwater_yaml::core_schema::as_str(value.as_scalar().expect("a scalar")).to_string()
}

/// A JSON list of scalars as the texts they hold.
fn words(value: &headwater_yaml::Value) -> Vec<String> {
    (value.as_seq().expect("a list").iter())
        .map(|item| word(&item.value))
        .collect()
}

/// The JSON form of `taxonomy migrate` states the plan the report states.
///
/// The issue exists for this case: a bot that reads the document and plans or
/// records a different migration from the one a person reading the report
/// sees. So every member below is held to a line the text run prints, over one
/// fixture with one mechanical step and two judgment steps, and then the
/// `--apply` run is held to the paths the text `--apply` run lists.
#[test]
fn the_json_form_states_the_plan_the_report_states() {
    let root = Root::new("json-states-the-plan");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate(Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    let documents = [
        "docs/decisions/0001-the-live-document.md",
        "docs/decisions/0002-the-second-live-document.md",
        "docs/decisions/0003-the-document-still-being-written.md",
    ];
    let before: Vec<String> = documents.iter().map(|path| root.read(path)).collect();

    let text = root.migrate("2.0.0", &[]);
    assert_eq!(text.code, Some(0), "{text:?}");
    let json = root.migrate("2.0.0", &["--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    let document = document_of(&json);

    assert_eq!(word(&member(&document, "version")), "1.0");
    assert_eq!(word(&member(&document, "from")), "1.0.0");
    assert_eq!(word(&member(&document, "to")), "2.0.0");
    assert_eq!(word(&member(&document, "applied")), "false");
    let payload_at = word(&member(&document, "payload"));
    assert!(
        text.out.contains(&format!("payload  {payload_at}")),
        "the report names the same payload: {text:?}"
    );
    assert!(
        words(&member(&document, "standing")).is_empty(),
        "no step stands, and the report says none: {json:?}"
    );

    let mechanical = member(&document, "mechanical");
    let mechanical = mechanical.as_seq().expect("`mechanical` is a list");
    assert_eq!(mechanical.len(), 1, "{json:?}");
    let step = &mechanical[0].value;
    let line = format!(
        "{}  becomes `{}`",
        word(&member(step, "at")),
        word(&member(step, "to"))
    );
    assert!(
        text.out.contains(&line),
        "the report states `{line}`: {text:?}"
    );
    assert_eq!(word(&member(step, "stands")), "false");
    let sites = member(step, "sites");
    let sites = sites.as_seq().expect("`sites` is a list");
    assert_eq!(sites.len(), 1, "{json:?}");
    let site = &sites[0].value;
    assert_eq!(word(&member(site, "kind")), "front");
    assert_eq!(word(&member(site, "path")), documents[2]);
    assert_eq!(word(&member(site, "key")), "status");
    assert!(
        text.out.contains(&format!("{}  `status`", documents[2])),
        "the report names the same site: {text:?}"
    );

    let tasks = member(&document, "tasks");
    let tasks = tasks.as_seq().expect("`tasks` is a list");
    assert_eq!(tasks.len(), 2, "{json:?}");
    assert!(text.out.contains("2 tasks for an author"), "{text:?}");
    for task in tasks {
        let at = word(&member(&task.value, "at"));
        let sentence = word(&member(&task.value, "sentence"));
        let said = word(&member(&task.value, "task"));
        assert!(
            text.out.contains(&format!("{at}  {sentence}")),
            "the report states the step `{at}`: {text:?}"
        );
        assert!(
            text.out.contains(&format!("task  {said}")),
            "the report states the task `{said}`: {text:?}"
        );
    }
    assert!(
        tasks.iter().any(|task| word(&member(&task.value, "task"))
            .contains("Say whether the argument this document makes is closed")),
        "{json:?}"
    );
    // One task reaches the two live documents and the other reaches nothing,
    // and each says so in the words the report prints.
    let mut keys: Vec<String> = Vec::new();
    let mut nothing = 0;
    for task in tasks {
        let sites = words(&member(&task.value, "sites"));
        let reached = member(&task.value, "reached");
        match sites.is_empty() {
            true => {
                nothing += 1;
                let reached = word(&reached);
                assert!(
                    text.out.contains(&format!("      {reached}\n")),
                    "the report states `{reached}`: {text:?}"
                );
            }
            false => {
                assert_eq!(word(&reached), "null", "{json:?}");
                keys.extend(sites);
            }
        }
    }
    assert_eq!(nothing, 1, "{json:?}");
    assert_eq!(keys, documents[..2].to_vec(), "{json:?}");
    for key in &keys {
        assert!(
            text.out.contains(&format!("      {key}\n")),
            "the report names `{key}` under a task: {text:?}"
        );
    }
    assert_eq!(word(&member(step, "reached")), "null", "{json:?}");
    assert!(words(&member(&document, "placed")).is_empty(), "{json:?}");
    let adoption = member(&document, "adoption");
    let pinned = member(&adoption, "from");
    assert_eq!(word(&member(&pinned, "version")), "1.0.0");
    assert_eq!(word(&member(&adoption, "to")), "2.0.0");
    let digest = word(&member(&pinned, "digest"));
    assert!(
        text.out
            .contains(&format!("{{version: 1.0.0, digest: {digest}}}")),
        "the report states the digest the lock records: {text:?}"
    );

    let would = member(&document, "would_write");
    assert_eq!(word(&member(&would, "values")), "1");
    assert_eq!(word(&member(&would, "files")), "2");
    assert!(
        text.out.contains("1 value in 2 files would be written"),
        "{text:?}"
    );
    assert_eq!(word(&member(&document, "written")), "null");
    for (path, was) in documents.iter().zip(&before) {
        assert_eq!(&root.read(path), was, "a dry run wrote {path}");
    }

    // The same `--apply`, once as text over a twin and once as JSON here.
    let twin = Root::new("json-states-the-plan-text");
    assert_eq!(twin.publish("1.0.0").code, Some(0));
    twin.candidate(Some(&payload()));
    assert_eq!(twin.publish("2.0.0").code, Some(0));
    let text = twin.migrate("2.0.0", &["--apply"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    let listed: Vec<String> = (text.out.lines())
        .skip_while(|line| !line.trim_start().starts_with("wrote "))
        .skip(1)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();

    let applied = root.migrate("2.0.0", &["--apply", "--json"]);
    assert_eq!(applied.code, Some(0), "{applied:?}");
    let document = document_of(&applied);
    assert_eq!(word(&member(&document, "applied")), "true");
    let written = member(&document, "written");
    assert_eq!(word(&member(&written, "values")), "1");
    let files = words(&member(&written, "files"));
    assert_eq!(files, listed, "the text run lists the same files: {text:?}");
    assert!(files.contains(&documents[2].to_string()), "{applied:?}");
    assert!(
        files.contains(&".headwater/taxonomy.lock".to_string()),
        "{applied:?}"
    );
    assert!(
        root.read(documents[2]).contains("status: outline"),
        "the mechanical step wrote its one target"
    );
}

/// A refused `--apply` under `--json` writes no document (HW-DR-0043).
///
/// The text run prints the whole plan and then refuses, and a document written
/// before that refusal would be a plan for a migration that did not happen.
#[test]
fn a_refused_apply_under_json_writes_no_document() {
    let root = Root::new("bundle-source-stands-apply-json");
    let path = root.register();
    assert_eq!(root.publish("1.0.0").code, Some(0));
    root.candidate_of(&[], Some(&register_payload("specification")));
    assert_eq!(root.publish("2.0.0").code, Some(0));
    let before = root.read(path);

    let ran = root.migrate("2.0.0", &["--apply", "--json"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.out.is_empty(), "a refusal writes no document: {ran:?}");
    assert!(
        ran.err.contains("would rewrite"),
        "the refusal says what it stopped: {ran:?}"
    );
    assert_eq!(root.read(path), before, "no byte of the document moved");
    assert!(
        !root.read(".headwater/taxonomy.lock").contains("adoption:"),
        "a refused run records no migration: {ran:?}"
    );

    // The dry run of the same tree writes the document, and `standing` is what
    // a bot reads to know that `--apply` will refuse.
    let dry = root.migrate("2.0.0", &["--json"]);
    assert_eq!(dry.code, Some(0), "{dry:?}");
    let document = document_of(&dry);
    let standing = words(&member(&document, "standing"));
    assert_eq!(standing.len(), 1, "{dry:?}");
    assert!(standing[0].contains("decision_register"), "{dry:?}");
    // The step that stands lists no site, as the report lists none: a site
    // under a step this run refuses would read as a plan to write it.
    let mechanical = member(&document, "mechanical");
    let step = (mechanical.as_seq().expect("a list").iter())
        .find(|step| word(&member(&step.value, "at")) == standing[0])
        .expect("the step that stands is a mechanical step");
    assert_eq!(word(&member(&step.value, "stands")), "true", "{dry:?}");
    assert!(
        member(&step.value, "sites")
            .as_seq()
            .expect("a list")
            .is_empty(),
        "{dry:?}"
    );
    assert_eq!(word(&member(&document, "written")), "null", "{dry:?}");
}

/// A task whose step stands is in the document as standing, with no site.
///
/// The step is a choice between two kinds over the bundle-declared
/// `decision_register`, which the candidate under this repository's selection
/// still declares. The report prints the stands sentence under the task and
/// names no document, and a document that said `stands: false` would tell a
/// bot that an author still has work there.
#[test]
fn the_json_form_states_a_task_that_stands_as_the_report_does() {
    let root = Root::new("json-task-stands");
    root.register();
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload = "# SPDX-License-Identifier: Apache-2.0\n\nmigration:\n  format: 1\n  from: \
                   \">=1 <2\"\n  to: \">=2 <3\"\n\nsteps:\n  - subject: kind\n    from: \
                   decision_register\n    to: [specification, decision]\n    task: >-\n      Say \
                   which kind each register becomes.\n    because: >-\n      The register and \
                   the decisions were one kind.\n";
    root.candidate_of(&[], Some(payload));
    let published = root.publish("2.0.0");
    assert_eq!(published.code, Some(0), "{published:?}");

    let text = root.migrate("2.0.0", &[]);
    assert_eq!(text.code, Some(0), "{text:?}");
    let json = root.migrate("2.0.0", &["--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    let document = document_of(&json);

    let tasks = member(&document, "tasks");
    let tasks = tasks.as_seq().expect("`tasks` is a list");
    assert_eq!(tasks.len(), 1, "{json:?}");
    let task = &tasks[0].value;
    let at = word(&member(task, "at"));
    assert_eq!(word(&member(task, "stands")), "true", "{json:?}");
    assert!(words(&member(task, "sites")).is_empty(), "{json:?}");
    assert_eq!(word(&member(task, "reached")), "null", "{json:?}");
    assert_eq!(words(&member(&document, "standing")), vec![at.clone()]);
    assert!(
        text.out.contains(&format!(
            "task  Say which kind each register becomes.\n      {STANDS}"
        )),
        "the report prints the stands sentence under the task `{at}`: {text:?}"
    );
}

/// A candidate that does not resolve is a question the run could not ask, and
/// the document says `null` where the report says "could not tell".
///
/// An empty `standing` list would state that no step stands, which is an
/// answer, and a bot that read it would apply a payload nobody checked. The
/// candidate here declares an identifier scheme this repository's overlay
/// does not address, which is the recipe `diff.rs` uses for the same state.
#[test]
fn the_json_form_states_a_question_the_run_could_not_ask_as_null() {
    let root = Root::new("json-unresolved");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let mut edits: Vec<(&[&str], &[&str])> = CANDIDATE.to_vec();
    edits.push((
        &["identifier_schemes:", "  decision_id:"],
        &[
            "identifier_schemes:",
            "  spec_id: {pattern: \"SPEC-{namespace}-{slug}\", namespace: HW, allocation: \
             reconcile-first}",
            "  decision_id:",
        ],
    ));
    root.candidate_of(&edits, Some(&payload()));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let text = root.migrate("2.0.0", &[]);
    assert!(
        text.out
            .contains("the candidate did not resolve under this repository's overlays"),
        "{text:?}"
    );
    let json = root.migrate("2.0.0", &["--json"]);
    assert_eq!(json.code, text.code, "{json:?}");
    let document = document_of(&json);
    assert_eq!(word(&member(&document, "standing")), "null", "{json:?}");
    assert_eq!(
        member(&document, "mechanical")
            .as_seq()
            .expect("a list")
            .len(),
        1,
        "the run went on past the question it could not ask: {json:?}"
    );
}

/// A site nothing writes is in the document as the report states it.
///
/// A kind a homogeneous shelf carries reaches a `placement` site, and the
/// sentence the report prints for it is the `why` of the site and an entry of
/// `placed`. A writer that dropped the arm would print "0 values" with no
/// statement of why, and so would a document that dropped it.
#[test]
fn the_json_form_states_a_site_by_placement_as_the_report_does() {
    let root = Root::new("json-kind-by-placement");
    assert_eq!(root.publish("1.0.0").code, Some(0));
    let payload =
        std::fs::read_to_string(fixtures().join("kinds-1-to-2.yml")).expect("the payload reads");
    root.candidate_of(&KIND, Some(&payload));
    assert_eq!(root.publish("2.0.0").code, Some(0));

    let text = root.migrate("2.0.0", &[]);
    assert_eq!(text.code, Some(0), "{text:?}");
    let json = root.migrate("2.0.0", &["--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    let document = document_of(&json);

    let mechanical = member(&document, "mechanical");
    let whys: Vec<String> = (mechanical.as_seq().expect("a list").iter())
        .flat_map(|step| {
            let sites = member(&step.value, "sites");
            (sites.as_seq().expect("a list").iter())
                .filter(|site| word(&member(&site.value, "kind")) == "placement")
                .map(|site| word(&member(&site.value, "why")))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(!whys.is_empty(), "a placement site: {json:?}");
    for why in &whys {
        assert!(
            text.out.contains(&format!("    {why}\n")),
            "the report states `{why}`: {text:?}"
        );
        assert!(why.contains("which is homogeneous"), "{json:?}");
    }
    assert_eq!(words(&member(&document, "placed")), whys, "{json:?}");
    let would = member(&document, "would_write");
    assert_eq!(word(&member(&would, "values")), "0", "{json:?}");
    assert!(
        text.out.contains("0 values in 1 file would be written"),
        "{text:?}"
    );
}
