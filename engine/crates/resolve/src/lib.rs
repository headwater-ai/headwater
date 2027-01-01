// SPDX-License-Identifier: Apache-2.0
//! The overlay resolver: a base package and its overlays merged into one
//! validated taxonomy.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#customization-by-composition):
//! "A taxonomy is one logical document. The engine assembles it from a base
//! package plus zero or more overlays, and it resolves to a single validated
//! object." This crate is that assembly.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) puts
//! it first on the list of components that every check trusts silently: "A
//! resolver bug corrupts every check, projection, and conformance claim at
//! once. A committed and diffable lock decreases the risk but does not test the
//! resolver. The resolver carries its own round-trip and confluence fixtures."
//! Those fixtures are `fixtures/`, and they are the deliverable rather than the
//! decoration.
//!
//! # The order, and why it is not the obvious one
//!
//! 1. **Validate every source.** The engine never applies a taxonomy that does
//!    not validate, and there is no partial-load mode.
//! 2. **Check confluence, statically.** Before anything merges, so that the
//!    answer does not depend on the order the resolver happened to pick, and so
//!    that a publisher can prove ahead of a release that every subset of its
//!    bundles resolves.
//! 3. **Apply every operation.** Each one asserts a precondition about the tree
//!    it meets, and a failed precondition is an error rather than a silent
//!    promotion to another operation.
//! 4. **Resolve every reference.** Last, over the merged tree. An overlay that
//!    overrides `vocabularies.lifecycle_state` expects the facet that reads it
//!    to follow, and an early resolution would freeze the base list before any
//!    overlay was read.
//! 5. **Check the core, on the result.** Never on an operation. An overlay is
//!    rejected when the result fails a requirement, and the message names the
//!    operation that removed the last satisfier.
//!
//! # Resolving and validating are two operations, and the lock is what joins them
//!
//! [`resolve`] is the five steps above, which is what
//! [the engine architecture](../../../../docs/spec/engine-architecture.md#pipeline) gives the
//! verb: "merges the base taxonomy and overlays, validates against the
//! meta-schema, and writes a content-hashed lock". [`Resolution::validate`] is
//! the rest of [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s list — the rules that read the result and report on it
//! rather than decide a merge. [`rules::RULES`] is the accounting of both.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) also rules that "the engine never applies a taxonomy that does not
//! validate" and that there is no partial-load mode. That rule is enforced by
//! the artifact rather than by the call graph: `headwater taxonomy resolve`
//! writes a lock only when every rule passes, and everything downstream reads
//! the lock and never the sources. A caller cannot forget to validate, because
//! a caller has nothing else to read.
//!
//! # What this replaced
//!
//! Two stand-ins, in two languages, both add-only and both labeled temporary in
//! their own source: `headwater_census::standin` and `tools/abox-check.py`.
//! They agreed with each other on 36 typed documents and 203 edge halves over
//! this repository, and that agreement is kept as a regression: the recorded
//! censuses and graphs did not move when the resolver replaced them. The
//! agreement was never evidence that either one was right, because both read
//! three files through one add-only shape and neither resolved a reference or
//! merged an address deeper than a member.
//!
//! # Example
//!
//! ```no_run
//! let repository = headwater_resolve::repository(std::path::Path::new(".."))
//!     .expect("this repository resolves");
//! assert_eq!(repository.consumer.corpus_roots, ["docs"]);
//! ```

pub mod assembly;
pub mod confluence;
pub mod containment;
pub mod core;
pub mod declared_overlay;
pub mod delivered;
pub mod descriptor;
pub mod error;
pub mod first_run;
pub mod flatten;
pub mod merge;
pub mod migration;
pub mod namespace;
pub mod one_file;
pub mod operation;
pub mod order;
pub mod package;
pub mod references;
pub mod release;
pub mod render;
pub mod roots;
pub mod rules;
pub mod selection;
pub mod shelf_path;
pub mod sites;
pub mod source;
pub mod spelling;
pub mod template;
pub mod tool;
pub mod unread_key;
pub mod unread_shelf;

pub use error::{render as render_errors, ResolveError, ResolveErrorKind};
pub use operation::{OpKind, Operation};
pub use package::{Adopted, Consumer};
pub use source::{Role, Source};

use headwater_meta::MetaSchema;
use headwater_yaml::{Mapping, Span, Value};
use std::path::Path;

/// Where every rule of `taxonomy validate` runs. See [`rules::RULES`], which is
/// the table, and [`rules::WAITING`], which is what no phase decides yet.
pub use rules::{Ran, RULES, RULE_SET, WAITING};

/// One resolution.
#[derive(Clone, Debug)]
pub struct Resolution {
    /// The resolved taxonomy: one mapping, references resolved, core satisfied.
    pub taxonomy: Mapping,
    /// The sources that produced it, in application order.
    pub sources: Vec<String>,
    /// Every operation applied, in application order.
    pub operations: Vec<Operation>,
    /// The base package's own declarations, before any operation applied:
    /// what [`list_owners`] replays the operations over.
    pub base: Mapping,
    /// Every operation that made the declaration it addresses into, rather
    /// than reaching into one that was there. See [`Founding`].
    pub founded: Vec<Founding>,
    /// Every `override` and `remove` that a selected bundle holds, in
    /// application order. See [`Rewrite`].
    pub rewrites: Vec<Rewrite>,
    /// The corpus roots a `{root}` shelf path was filled with, or a projection
    /// output that opens with `{root}` or `{root:<id>}`, or a facet that takes
    /// its value from the root, and empty unless there is at least one of them
    /// ([`shelf_path`]). The lock
    /// records them, so that a change of the corpus root is a stale lock.
    pub filled_roots: Vec<String>,
    /// The identifier of each of `filled_roots`, in that order, and empty where
    /// the declaration gives its roots none. The lock records them too, because
    /// two identifiers can change places while the paths stay (HW-DR-0207).
    pub filled_root_ids: Vec<String>,
    /// The corpus namespace that the consumer declaration stated, and `None`
    /// where it stated none, an overlay that states one included. The lock
    /// records it, because the declaration is no source of the lock and an
    /// edit of the value would otherwise reach no check (#2579).
    pub declared_namespace: Option<String>,
    /// The agent tool this resolve kept projections for, in the words of the
    /// member ([`tool::name_of`]), and `None` where no projection names a tool
    /// or where this is the publisher's reading. The lock records it, because
    /// the declaration is no source of the lock (#2791).
    pub harness: Option<String>,
    /// The position in the merged `projections` of each entry that is for
    /// another tool, in ascending order. [`Resolution::list_owners`] reads it.
    pub left_out: Vec<usize>,
}

/// An `override` or a `remove` that a bundle holds.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// states that a bundle holds neither, and the resolver applied both until
/// #2342. The role is the source's [`Source::selected_as`], which is `Some`
/// exactly for a bundle. A base, an adopter's overlay and an assembly overlay
/// are `None`, so none of them is read here. `add_to` and `remove_from` are
/// not rewrites: whether a bundle may write into a list is open under
/// HW-OBL-0031.
///
/// `taxonomy publish` refuses a package whose bundles hold one, and `taxonomy
/// resolve` and `taxonomy validate` refuse a repository whose selected bundle
/// holds one, through [`Resolution::unrewritten`] (#2386). From v0.10.0 to
/// v0.14.0 the two warned and still resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewrite {
    /// Index into [`Resolution::sources`]: the bundle that holds it.
    pub source: usize,
    /// The operation as the bundle writes it, such as
    /// `override.kinds.obligation_record.lifecycle`.
    pub at: String,
    pub span: Span,
}

impl Rewrite {
    /// The rewrites among `operations`, read against the ordered `sources`.
    fn among(operations: &[Operation], sources: &[Source]) -> Vec<Rewrite> {
        operations
            .iter()
            .filter(|op| matches!(op.kind, OpKind::Override | OpKind::Remove))
            .filter(|op| {
                sources
                    .get(op.source)
                    .is_some_and(|source| source.selected_as.is_some())
            })
            .map(|op| Rewrite {
                source: op.source,
                at: op.at(),
                span: op.span,
            })
            .collect()
    }
}

/// The rule a [`Rewrite`] breaks, and the remedy, as every message states it.
pub const REWRITE_REMEDY: &str = "A bundle holds no `override` and no `remove` (distribution \
     and federation). Move each one into an assembly overlay, the hub layer (HW-DR-0145), which \
     applies after every bundle it selects, or into the adopter's overlay, which applies after \
     every bundle";

/// An operation that creates the declaration its address reaches into.
///
/// An overlay addresses a path: `kinds.decision.facets` writes `facets` into
/// the `decision` kind, and the author of that line believed a `decision` kind
/// was there to write into. Nothing in the merge requires one. [`apply`] grafts
/// through a missing key by creating it, so the same line against a base that
/// declares no `decision` kind *makes* one, holding two keys and nothing else.
///
/// # Why it is a reading rather than a refusal
///
/// The state it names is the one an upgrade produces and nothing reports.
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#versioning-by-measured-compatibility)
/// measures `addressability` by whether the adopter's overlay still resolves,
/// and this case resolves: a base that renames `decision` to `ruling` leaves
/// the overlay addressing a path that now has no base under it, and the
/// operation puts the old name back. The resolver reports nothing, the
/// candidate resolves, and the corpus is left holding a declaration its
/// taxonomy removed.
///
/// So the resolver records it, the lock carries the record forward,
/// `taxonomy diff` reads the record the candidate adds to the one the lock
/// already held as the `addressability` dimension, `taxonomy validate` states
/// the record of the resolution in front of it on standard output and
/// `taxonomy resolve` reports it on standard error. No verb refuses on it,
/// under any flag, and no exit status moves because of it.
/// [#193](https://github.com/headwater-ai/headwater/issues/193) ruled that, and
/// the reason is that a founding is a property of the application order and not
/// of the resolved taxonomy. Two overlays that write leaves nowhere near each
/// other commute, and the one that reaches into a kind records a founding only
/// in the orders where it runs before the one that declares it. A refusal would
/// therefore refuse one legal order of a pair that [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s confluence rule
/// certifies as one resolution, and accept the other.
/// `a_commuting_pair_records_a_founding_in_one_order_and_not_the_other` in
/// `tests/founded.rs` is that reason as a case, over the committed
/// `two-adds-into-one-kind` fixture.
///
/// # It is derived from the merge and not from a second walk
///
/// The value is computed inside [`apply`], against the tree each operation is
/// applied to at its own position in the application order. A second walk over
/// the sources could disagree with the merge about which key was there, and the
/// two answers would then differ on exactly the case this type is about: an
/// address whose parent one earlier overlay supplies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Founding {
    /// Index into [`Resolution::sources`].
    pub source: usize,
    /// The operation as an overlay writes it: `add.kinds.decision.facets`.
    pub at: String,
    /// The address the operation names.
    pub address: String,
    /// The shallowest path this operation creates on the way to its address.
    /// The operation makes this key and every key between it and the address.
    pub founds: String,
    pub span: Span,
}

impl Founding {
    /// One line a reader acts on, without the source, which a caller prints.
    pub fn sentence(&self) -> String {
        sentence(&self.at, &self.founds)
    }

    /// The same founding with its source named rather than indexed.
    pub fn record(&self, sources: &[String]) -> FoundingRecord {
        FoundingRecord {
            source: sources
                .get(self.source)
                .cloned()
                .unwrap_or_else(|| "a source this resolution does not name".to_string()),
            at: self.at.clone(),
            founds: self.founds.clone(),
        }
    }
}

/// One founding with its source named rather than indexed, which is the form
/// that outlives the resolution that produced it.
///
/// [`Founding::source`] is an index into [`Resolution::sources`], so it means
/// nothing outside the one resolution it came out of. A lock carries a founding
/// record forward to the next release, and `taxonomy diff` compares the record
/// the lock holds against the record the candidate produces, so both sides need
/// a form that does not depend on a list neither side shares.
///
/// # The identity is the operation and the key it makes, and not the source
///
/// [`FoundingRecord::key`] reads `at` and `founds` and never `source`. The two
/// sides of a diff read the same overlay out of two different places — the
/// consumer's own tree on the side the lock was written from, and the fetched
/// artifact on the candidate side — so the path differs on every founding a
/// release carries through unchanged. The path is what a reader needs printed
/// and the operation is what decides whether two records are the same founding.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FoundingRecord {
    /// The source that carries the operation, as the resolution named it.
    pub source: String,
    /// The operation as an overlay writes it: `add.kinds.decision.facets`.
    pub at: String,
    /// The shallowest path this operation creates on the way to its address.
    pub founds: String,
}

impl FoundingRecord {
    /// One line a reader acts on, in the wording [`Founding::sentence`] uses.
    pub fn sentence(&self) -> String {
        sentence(&self.at, &self.founds)
    }

    /// What makes two records the same founding across two resolutions.
    pub fn key(&self) -> (&str, &str) {
        (self.at.as_str(), self.founds.as_str())
    }
}

/// The one wording of a founding, which three verbs print and a fourth compares.
fn sentence(at: &str, founds: &str) -> String {
    format!(
        "{at} makes `{founds}` rather than reaching into it, so the address resolves because this \
         operation creates what it addresses"
    )
}

impl Resolution {
    /// The resolved taxonomy as a source that loads to the same tree.
    ///
    /// This is also the text that the lock hashes, and the two are the same text
    /// on purpose. See [`crate::render`].
    pub fn render(&self) -> String {
        render::render(&self.taxonomy)
    }

    /// Every rule of `taxonomy validate` that reads the result.
    ///
    /// It is separate from [`resolve`] because the five steps of a resolution
    /// decide a merge and these rules report on a taxonomy. A merge fixture
    /// resolves a base cut down to the declarations one case needs, and holding
    /// that to purpose completeness would bury each case in the declarations it
    /// is not about. What holds the guarantee instead is the lock: nothing
    /// downstream reads a source, and a lock is written only when this returns
    /// nothing.
    pub fn validate(&self) -> Vec<ResolveError> {
        let mut refusals = rules::check(&self.taxonomy);
        // A refused shelf path names the source that wrote it, as a refused
        // projection does (#1758), because the author has to find the line
        // (#1967). Every other refusal keeps the source it was raised with.
        for refusal in &mut refusals {
            let contained = matches!(
                refusal.kind,
                error::ResolveErrorKind::Invalid {
                    rule: "projection targets",
                    ..
                }
            );
            let path: Vec<String> = refusal.at.split('.').map(str::to_string).collect();
            if contained && path.len() == 3 && path[0] == "shelves" && path[2] == "path" {
                let owner = value_owner(&self.base, &self.operations, &path);
                if let Some(name) = owner.and_then(|index| self.sources.get(index)) {
                    refusal.source = name.clone();
                }
            }
        }
        // A bare name that a `remove` orphaned is reported against the removal,
        // as a `$`-reference it orphaned is in `resolve` (HW-OBL-0032). The rule
        // finds the orphan over the result and cannot see the operations, so
        // the blame is added here. "Covers" is decided by the block that would
        // declare the name, never by the name alone, and a refusal that no
        // `remove` covers keeps its line byte for byte.
        let orphans = rules::dangling(&self.taxonomy);
        for refusal in &mut refusals {
            let error::ResolveErrorKind::Invalid {
                rule: rule @ "referential integrity",
                message,
            } = &refusal.kind
            else {
                continue;
            };
            let Some(found) = orphans
                .iter()
                .find(|found| found.at == refusal.at && found.message() == *message)
            else {
                continue;
            };
            let Some(operation) = found
                .declarations()
                .iter()
                .find_map(|path| culprit(&self.operations, path))
            else {
                continue;
            };
            let removed = operation.address.to_string();
            *refusal = ResolveError::new(
                error::ResolveErrorKind::Invalid {
                    rule,
                    message: found.blamed(&removed),
                },
                self.sources
                    .get(operation.source)
                    .map_or("", String::as_str),
                &operation.at(),
                operation.span,
            );
        }
        refusals
    }

    /// Every operation that makes what it addresses, as the text two verbs print.
    ///
    /// One copy, because `taxonomy validate` states it and `taxonomy resolve`
    /// reports it, and two renderings could disagree about what a founding is.
    /// The wording of each line is [`Founding::sentence`], which
    /// `headwater_compat::addressability` also prints, so a reader who meets the
    /// reading at two verbs meets one sentence.
    ///
    /// The heading carries its own count, on the precedent
    /// [`rules::render`] sets for `WAITING`: a list that empties says so rather
    /// than looking like a list nobody printed. The trailing note prints only
    /// when the count is non-zero, and it is the one place the reason lives.
    /// Every founding of this resolution, with each source named.
    ///
    /// This is what a lock writes down and what `taxonomy diff` compares. See
    /// [`FoundingRecord`].
    pub fn founding_records(&self) -> Vec<FoundingRecord> {
        self.founded
            .iter()
            .map(|founding| founding.record(&self.sources))
            .collect()
    }

    pub fn foundings(&self) -> String {
        let mut out = format!(
            "operations that make what they address: {}\n",
            self.founded.len()
        );
        for founding in &self.founded {
            out.push_str(&format!("  {}\n", self.sources[founding.source]));
            out.push_str(&format!("    {}\n", founding.sentence()));
        }
        if !self.founded.is_empty() {
            out.push_str(
                "  Nothing here refuses a founding. The precondition of an `add` is about the \
                 addressed key alone, so the resolver creates what it needs on the way down and \
                 two overlays commute. `taxonomy diff` reads this record against the record the \
                 lock carries, as the `addressability` dimension: a founding this release \
                 introduces is a break, and one the release the lock names already carried is \
                 not.\n",
            );
        }
        out
    }

    /// [`list_owners`] of a list of this resolution, by its position in
    /// [`Resolution::taxonomy`]. The replay counts the merged `projections`,
    /// and that list also holds the entries for another agent tool.
    pub fn list_owners(&self, path: &[String]) -> Option<Vec<usize>> {
        kept_owners(&self.base, &self.operations, &self.left_out, path)
    }

    /// Refuse a repository whose selected bundles hold an `override` or a
    /// `remove`: one lead that states the rule and the remedy, then one error
    /// for each [`Rewrite`], at its span in the bundle, in application order.
    /// `taxonomy resolve` and `taxonomy validate` call it before any lock work.
    pub fn unrewritten(&self) -> Result<(), Vec<ResolveError>> {
        let Some(first) = self.rewrites.first() else {
            return Ok(());
        };
        let mut out = vec![package::refusal_at(
            &self.sources[first.source],
            &format!(
                "a selected bundle holds {} `override` or `remove` operation(s). {REWRITE_REMEDY}.",
                self.rewrites.len()
            ),
        )];
        out.extend(self.rewrites.iter().map(|rewrite| {
            ResolveError::new(
                ResolveErrorKind::SourceRefused(
                    "a bundle holds no `override` and no `remove`".to_string(),
                ),
                &self.sources[rewrite.source],
                &rewrite.at,
                rewrite.span,
            )
        }));
        Err(out)
    }
}

/// A repository resolved: what it walks, and the taxonomy it walks it with.
#[derive(Clone, Debug)]
pub struct Repository {
    pub consumer: Consumer,
    pub resolution: Resolution,
}

/// Resolve a repository from its consumer declaration.
pub fn repository(root: &Path) -> Result<Repository, Vec<ResolveError>> {
    let consumer = package::consumer(root)?;
    let sources = package::sources(root, &consumer)?;
    let resolution = resolve_corpus(&sources, &consumer)?;
    Ok(Repository {
        consumer,
        resolution,
    })
}

/// Resolve a base package and its overlays.
///
/// The first source is the taxonomy, and every source after it is an overlay,
/// in the order the consumer selected them. The resolver applies them in that
/// order with two changes: a bundle applies after every bundle it names in
/// `requires`, and the adopter's overlay or an assembly's hub layer applies
/// after every other overlay (#2022, HW-DR-0145, [`order`]). The order is fixed so that one resolution produces
/// one lock, and [`Resolution::sources`] records it. The confluence check is
/// what makes the rest of the choice a formality rather than a decision.
///
/// This is the publisher's reading: no consumer declaration was read, so a
/// shelf path that opens with `{root}` keeps it ([`shelf_path`]). A consumer
/// resolves with [`resolve_corpus`].
pub fn resolve(sources: &[Source]) -> Result<Resolution, Vec<ResolveError>> {
    resolve_in(sources, None)
}

/// Resolve a consumer's sources under its declaration: as [`resolve`], and
/// every shelf path that opens with `{root}` is read from the corpus root,
/// so is every projection output that names one, every open scheme takes the declared namespace, and every projection for an
/// agent tool that the declaration does not select is left out ([`tool`]).
///
/// It takes the whole declaration, so that a caller that holds one cannot drop
/// a value of it without writing so.
pub fn resolve_corpus(
    sources: &[Source],
    consumer: &Consumer,
) -> Result<Resolution, Vec<ResolveError>> {
    resolve_in(sources, Some(consumer))
}

fn resolve_in(
    sources: &[Source],
    consumer: Option<&Consumer>,
) -> Result<Resolution, Vec<ResolveError>> {
    let roots = consumer.map(Consumer::roots);
    let declared = consumer.and_then(|consumer| consumer.namespace.as_ref());
    let schema = MetaSchema::shipped().map_err(|error| {
        vec![ResolveError::new(
            ResolveErrorKind::SourceRefused(error.to_string()),
            "the shipped meta-schema",
            "",
            Span::default(),
        )]
    })?;

    let Some((base, overlays)) = sources.split_first() else {
        return Err(vec![ResolveError::new(
            ResolveErrorKind::WrongRole {
                expected: "a base package, and a resolution needs one",
            },
            "",
            "",
            Span::default(),
        )]);
    };
    if base.role != Role::Taxonomy {
        return Err(vec![ResolveError::new(
            ResolveErrorKind::WrongRole {
                expected: "a taxonomy source, which is what a base package is",
            },
            &base.name,
            "",
            base.root.span,
        )]);
    }

    // 1. Every source, against the meta-schema.
    let mut errors: Vec<ResolveError> = sources
        .iter()
        .flat_map(|source| source.validate(&schema))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }

    // The corpus namespace, which only the adopting corpus may declare, in its
    // declaration or in its overlay (HW-DR-0025, #2029, #2579). It is read
    // here and written after the merge.
    let corpus_namespace = namespace::corpus(sources, declared)?;

    // The application order: input order, which the consumer path makes name
    // order (`package::selected`, #1432), except that a bundle waits until
    // every bundle it names in `requires` has applied (HW-DR-0095), and the
    // adopter's overlay waits on every other overlay (#2022, `order`).
    let ordered = order::order(overlays)?;
    let sources: Vec<Source> = std::iter::once(base.clone())
        .chain(ordered.order.iter().map(|index| overlays[*index].clone()))
        .collect();
    let overlays = &sources[1..];

    let names: Vec<String> = sources.iter().map(|source| source.name.clone()).collect();
    let mut operations = Vec::new();
    for (index, overlay) in overlays.iter().enumerate() {
        match operation::read(index + 1, &overlay.name, &overlay.root) {
            Ok(read) => operations.extend(read),
            Err(found) => errors.extend(found),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let rewrites = Rewrite::among(&operations, &sources);

    let start = base
        .root
        .value
        .as_map()
        .cloned()
        .expect("a validated taxonomy source is a mapping");

    // A dependent write whose dependency the selection lacks, before the merge
    // turns it into "not a list" or a stub.
    let errors = order::unmet(&start, &sources, &operations, &ordered.missing);
    if !errors.is_empty() {
        return Err(errors);
    }

    // 2. Confluence, before anything merges. Source 0 is the base, which
    // requires nothing.
    let requires: Vec<Vec<usize>> = std::iter::once(Vec::new())
        .chain(
            ordered
                .requires
                .iter()
                .map(|named| named.iter().map(|at| at + 1).collect()),
        )
        .collect();
    let after: Vec<Vec<usize>> = std::iter::once(Vec::new())
        .chain(
            ordered
                .after
                .iter()
                .map(|bundles| bundles.iter().map(|at| at + 1).collect()),
        )
        .collect();
    let errors = confluence::check(&operations, &names, &requires, &after);
    if !errors.is_empty() {
        return Err(errors);
    }

    // 3. Apply.
    let (applied, founded) = apply(&start, &operations, &names)?;
    let merged = merge::canonical(Some(&start), &applied);
    // Each projection for another agent tool goes here: after every operation,
    // so an overlay can still `remove_from` one, and before every reader of
    // the list. The publisher's reading selects no tool and keeps them all.
    let (merged, left_out, harness) = match consumer {
        Some(consumer) => {
            let kept = tool::keep(merged, &consumer.harness)?;
            (kept.taxonomy, kept.left_out, kept.selection)
        }
        None => (merged, Vec::new(), None),
    };
    // Every scheme that states no namespace of its own takes the corpus one.
    // A scheme's own value always wins, and the fill is no operation, so it
    // takes no part in confluence or in what an operation founded.
    let merged = match &corpus_namespace {
        Some(value) => namespace::fill(merged, value),
        None => merged,
    };
    // Every `{namespace}` and `{namespace_lower}` a shelf `path` or `layout`
    // writes takes the corpus namespace (#2339), and a shelf path that opens
    // with `{root}` reads from the corpus root (HW-DR-0146), so the lock
    // carries the literal path. With no corpus namespace that placeholder
    // stays, and `Resolution::validate` refuses it with the one-line remedy.
    // Like the namespace fill, it is no operation. A refusal names the source
    // that wrote the path, because that is the line to edit. Under several
    // corpus roots `{root}` stays until the shape is validated below.
    let placeholders = shelf_path::Placeholders {
        namespace: corpus_namespace
            .as_ref()
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.as_str()),
        roots: roots.map_or(shelf_path::Reading::Kept, shelf_path::Reading::Declared),
    };
    let (merged, filled) = shelf_path::fill(merged, &placeholders).map_err(|mut errors| {
        for error in &mut errors {
            let path: Vec<String> = error.at.split('.').map(str::to_string).collect();
            if let [list, index, _] = path.as_slice() {
                if list == "projections" {
                    let at = index.parse().unwrap_or(usize::MAX);
                    error.source = projection_source(&start, &operations, &names, &left_out, at);
                    continue;
                }
            }
            if let Some(name) =
                value_owner(&start, &operations, &path).and_then(|index| names.get(index))
            {
                error.source = name.clone();
            }
        }
        errors
    })?;
    let filled_with = roots.filter(|_| filled.roots).unwrap_or_default();

    // A `remove` that left a reference reading nothing is reported against the
    // removal, because that is the edit a reader has to reconsider. This is the
    // `$`-reference half. The bare-name half is in `Resolution::validate`.
    let broken: Vec<ResolveError> = references::dangling(&merged, &schema)
        .into_iter()
        .map(|found| match culprit(&operations, &found.wanted) {
            Some(operation) => ResolveError::new(
                ResolveErrorKind::RemoveBreaksReference {
                    removed: operation.address.to_string(),
                    reference: found.reference.clone(),
                },
                &names[operation.source],
                &operation.at(),
                operation.span,
            ),
            None => ResolveError::new(
                ResolveErrorKind::ReferenceUnresolved(found.reference.clone()),
                "",
                &found.at,
                found.span,
            ),
        })
        .collect();
    if !broken.is_empty() {
        return Err(broken);
    }

    // 4. Resolve every reference, over the merged tree.
    let taxonomy = references::resolve(&merged, &schema)?;

    // The result is a taxonomy source, so it is held to the same shape its
    // sources were. A merge that produced something the meta-schema refuses is
    // this crate's defect and not an author's, and it is caught here rather
    // than by the first check that reads a declaration.
    //
    // It is also the one place a required member can go missing: every source
    // declares one and a `remove` takes it out of the result. So this is what
    // decides `edge provenance`, and `rules::RULES` records that rather than
    // carrying a rule that could never fire.
    let after = Source {
        name: "the resolved taxonomy".to_string(),
        role: Role::Taxonomy,
        root: headwater_yaml::Spanned::new(Value::Map(taxonomy.clone()), Span::default()),
        text: String::new(),
        selected_as: None,
        adopter: false,
        hub: false,
    };
    let errors = after.validate(&schema);
    if !errors.is_empty() {
        return Err(errors);
    }

    // 5. The core, on the result.
    let errors = core::check(&start, &taxonomy, &operations, &names);
    if !errors.is_empty() {
        return Err(errors);
    }

    // `{root}` stands for each of several corpus roots, so the resolved `path`
    // is a list (HW-DR-0207). It is written after both validations, because
    // the meta-schema admits a string alone: no author writes the list. The
    // identifiers of the roots go into each facet that takes its value from
    // one, for one root too, on the same terms.
    let taxonomy = shelf_path::give(&taxonomy, filled_with);
    let taxonomy = match filled_with.paths {
        several @ [_, _, ..] => shelf_path::expand(&taxonomy, several),
        _ => taxonomy,
    };

    Ok(Resolution {
        taxonomy,
        sources: names,
        operations,
        base: start,
        founded,
        rewrites,
        filled_roots: filled_with.paths.to_vec(),
        filled_root_ids: filled_with.ids.to_vec(),
        declared_namespace: declared.map(|scalar| scalar.value.text.clone()),
        harness: harness.map(str::to_string),
        left_out,
    })
}

/// [`list_owners`] of the list that is left when the items at `left_out` go,
/// which only `projections` loses any of ([`tool`]).
fn kept_owners(
    start: &Mapping,
    operations: &[Operation],
    left_out: &[usize],
    path: &[String],
) -> Option<Vec<usize>> {
    let merged = list_owners(start, operations, path)?;
    let left_out = |index: &usize| path == ["projections"] && left_out.contains(index);
    let kept = merged.into_iter().enumerate();
    Some(
        kept.filter(|(index, _)| !left_out(index))
            .map(|(_, source)| source)
            .collect(),
    )
}

/// The name of the source that wrote `projections.<at>`, and of every source
/// that wrote to the list where the replay cannot say which one did.
fn projection_source(
    start: &Mapping,
    operations: &[Operation],
    names: &[String],
    left_out: &[usize],
    at: usize,
) -> String {
    let path = ["projections".to_string()];
    let owner =
        kept_owners(start, operations, left_out, &path).and_then(|owners| owners.get(at).copied());
    let writers = match owner {
        Some(owner) => vec![owner],
        None => list_writers(start, operations, &path),
    };
    let named: Vec<&str> = writers.iter().map(|at| names[*at].as_str()).collect();
    named.join(", ")
}

/// Which source wrote each item of the list at `path`, by its position in the
/// resolved taxonomy, as an index into [`Resolution::sources`].
///
/// A reader that refuses `projections.<i>` counts the merged list, and the
/// author it has to name is the source that wrote item `i` (#1758). The answer
/// replays the operations that reach the list over the base's own items, which
/// is the order [`apply`] grows it in: the base's items first, then each
/// `add_to` appends, `add` and `override` replace, `remove_from` takes out the
/// first item that is the same, and `remove` empties it.
///
/// `None` where the replay cannot answer: an operation rewrites a block above
/// the list or a member below it, writes a list as something other than a
/// list, or names an item the list does not hold. A caller then names every
/// source that wrote to the list, rather than guessing one.
pub fn list_owners(
    start: &Mapping,
    operations: &[Operation],
    path: &[String],
) -> Option<Vec<usize>> {
    let mut items: Vec<(usize, Value)> = match merge::lookup(start, path) {
        Some(found) => found
            .value
            .as_seq()?
            .iter()
            .map(|item| (0, item.value.clone()))
            .collect(),
        None => Vec::new(),
    };
    for operation in operations {
        let at = operation.address.segments();
        if at == path {
            match (operation.kind, &operation.value) {
                (OpKind::AddTo, Some(value)) => items.extend(
                    merge::items_of(value)
                        .into_iter()
                        .map(|item| (operation.source, item.value)),
                ),
                (OpKind::Add | OpKind::Override, Some(value)) => {
                    items = value
                        .value
                        .as_seq()?
                        .iter()
                        .map(|item| (operation.source, item.value.clone()))
                        .collect();
                }
                (OpKind::RemoveFrom, Some(value)) => {
                    for wanted in merge::items_of(value) {
                        let index = items
                            .iter()
                            .position(|(_, item)| merge::same(item, &wanted.value))?;
                        items.remove(index);
                    }
                }
                (OpKind::Remove, _) => items.clear(),
                (_, None) => return None,
            }
        } else if at.starts_with(path) || path.starts_with(at) {
            return None;
        }
    }
    Some(items.into_iter().map(|(source, _)| source).collect())
}

/// Which source wrote the value at `path` last, as an index into
/// [`Resolution::sources`].
///
/// The last operation whose address is `path`, or is above it with a value
/// that holds the rest of `path`, wrote it. Where none did, the base did if it
/// declares the value. `None` where nothing declares it, or where a `remove`
/// took it out after the last write, so that a caller names no source rather
/// than a wrong one.
pub fn value_owner(start: &Mapping, operations: &[Operation], path: &[String]) -> Option<usize> {
    let mut owner = merge::lookup(start, path).map(|_| 0);
    for operation in operations {
        let at = operation.address.segments();
        if !path.starts_with(at) {
            continue;
        }
        let rest = &path[at.len()..];
        match (operation.kind, &operation.value) {
            (OpKind::Remove, _) => owner = None,
            (_, Some(_)) if rest.is_empty() => owner = Some(operation.source),
            (_, Some(value)) => {
                if value
                    .value
                    .as_map()
                    .and_then(|map| merge::lookup(map, rest))
                    .is_some()
                {
                    owner = Some(operation.source);
                }
            }
            (_, None) => {}
        }
    }
    owner
}

/// Every source that wrote to the list at `path`, in source order: the base
/// where it declares the list, and each source with an operation on it.
pub fn list_writers(start: &Mapping, operations: &[Operation], path: &[String]) -> Vec<usize> {
    let mut writers: Vec<usize> = Vec::new();
    if merge::lookup(start, path).is_some() {
        writers.push(0);
    }
    for operation in operations {
        let at = operation.address.segments();
        if at.starts_with(path) || path.starts_with(at) {
            writers.push(operation.source);
        }
    }
    writers.sort_unstable();
    writers.dedup();
    writers
}

fn apply(
    start: &Mapping,
    operations: &[Operation],
    names: &[String],
) -> Result<(Mapping, Vec<Founding>), Vec<ResolveError>> {
    let mut tree = start.clone();
    let mut founded = Vec::new();
    for operation in operations {
        if let Some(founds) = makes(&tree, operation) {
            founded.push(Founding {
                source: operation.source,
                at: operation.at(),
                address: operation.address.to_string(),
                founds,
                span: operation.span,
            });
        }
        let path = operation.address.segments();
        let full = operation.address.to_string();
        // An `add` asserts its precondition about the base and not about
        // whatever another overlay has already put in the tree. See
        // [`merge`], which is where the reason is.
        if operation.kind == OpKind::Add {
            if let Some(declared) = merge::lookup(start, path) {
                return Err(vec![ResolveError::new(
                    ResolveErrorKind::AddCollides(error::Collision {
                        address: full,
                        declared_in: names.first().cloned().unwrap_or_default(),
                        declared: render::value(&declared.value),
                        adds: operation
                            .value
                            .as_ref()
                            .map(|value| render::value(&value.value))
                            .unwrap_or_default(),
                        lists: matches!(declared.value, Value::Seq(_))
                            && operation
                                .value
                                .as_ref()
                                .is_some_and(|value| matches!(value.value, Value::Seq(_))),
                    }),
                    &names[operation.source],
                    &operation.at(),
                    operation.span,
                )]);
            }
        }
        let result = match (operation.kind, &operation.value) {
            (OpKind::Add, Some(value)) => merge::graft_leaves(&tree, path, value, &full),
            (OpKind::Override, Some(value)) => {
                merge::graft(&tree, path, value, merge::Mode::Override, &full)
            }
            (OpKind::AddTo, Some(value)) => merge::add_to(&tree, path, value, &full),
            (OpKind::RemoveFrom, Some(value)) => merge::remove_from(&tree, path, value, &full),
            (OpKind::Remove, _) => merge::prune(&tree, path, &full),
            (_, None) => continue,
        };
        match result {
            Ok(next) => tree = next,
            Err(kind) => {
                return Err(vec![ResolveError::new(
                    kind,
                    &names[operation.source],
                    &operation.at(),
                    operation.span,
                )])
            }
        }
    }
    Ok((tree, founded))
}

/// The shallowest key on the way to an operation's address that the tree does
/// not hold, or `None` where every key above the address is there.
///
/// Read against the tree the operation is about to be applied to, which is what
/// makes the answer the merge's own. An address of one segment names a whole
/// block and reaches into nothing, so it never answers.
///
/// A `remove` is excluded, and it is the one operation for which a missing key
/// above the address is already reported: `merge::prune` refuses a path it
/// cannot walk. Everything else grafts a missing key into existence.
fn makes(tree: &Mapping, operation: &Operation) -> Option<String> {
    if operation.kind == OpKind::Remove {
        return None;
    }
    let above = operation.reaches_into();
    (1..=above.len())
        .find(|depth| merge::lookup(tree, &above[..*depth]).is_none())
        .map(|depth| above[..depth].join("."))
}

/// The `remove` whose address covers a path, if one does.
fn culprit<'a>(operations: &'a [Operation], wanted: &[String]) -> Option<&'a Operation> {
    operations
        .iter()
        .filter(|operation| operation.kind == OpKind::Remove)
        .find(|operation| wanted.starts_with(operation.address.segments()))
}
