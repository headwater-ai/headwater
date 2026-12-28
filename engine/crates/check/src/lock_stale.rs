// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.lock.stale`: a lock that its sources no longer resolve to, as an
//! error.
//!
//! `headwater check` takes its taxonomy from `.headwater/taxonomy.lock` alone,
//! so an edit to `.headwater/overlay.yml`, to a vendored package file, or to
//! the selection in `.headwater/taxonomy.yml` reached no check until somebody
//! ran `headwater taxonomy resolve`. Until then `check --strict` passed at exit
//! 0 over a taxonomy the author had already changed
//! ([#1975](https://github.com/headwater-ai/headwater/issues/1975)). In the
//! campaign's `change_taxonomy` scenario, 9 of 9 failures edited the overlay
//! and never resolved.
//!
//! This rule makes the cheap half of `taxonomy resolve --check` on every run,
//! and takes no declaration from the sources. It hashes each source the lock
//! records against the digest recorded for it. An overlay that is a block of
//! `.headwater/taxonomy.yml` is a source under that path, and its digest is
//! over the block alone (#2731). The rule also compares the package,
//! the version and the source list that `.headwater/taxonomy.yml` selects now,
//! in the order a resolve applies it (bundles in name order, each after every
//! bundle its `requires` names, `headwater_resolve::order`), with the ones the
//! lock records. So a reordered `bundles:` list is not a stale lock (#1432). The resolved text is a function
//! of the sources, of the resolver rules and, where a shelf path or an output
//! names a corpus root, of the corpus roots, and `lock.rules` already refuses a lock
//! written under other rules, so these comparisons reach the verdict that
//! `--check` reaches on the generated half without resolving anything. An edit
//! to `.headwater/taxonomy.yml` that changes no resolution, such as an
//! exclusion or the digest pin, gives no finding, and that is correct. The
//! corpus root changes no resolution unless the lock records that it filled
//! one into a shelf path or into a projection output (`corpus_roots`,
//! HW-DR-0146, HW-DR-0207). Where it does, roots that are not the recorded ones
//! are a stale lock, because every `{root}` shelf still reads from the old root
//! and the documents under the new one are untyped. The identifiers of the
//! roots are held with their paths, because a `{root:<id>}` output follows the
//! identifier. The corpus namespace that the declaration states is held the
//! same way (`corpus_namespace`, #2579): the lock records the declared value,
//! and a value that was added, removed or changed since is a stale lock,
//! because every scheme still mints under the old prefix.
//!
//! **Why not the full resolve.** `headwater_conformance::lock_current`
//! re-resolves and compares the result with the committed file, which is the
//! `lock.current` reading of `headwater conformance`. This crate cannot call
//! it, because `headwater-conformance` depends on this one, and a full resolve
//! would run on every warm, cached `check`. Measured on 2026-11-24 over this
//! repository, dev-release build, 3 runs each: `taxonomy resolve --check` took
//! 0.10 s wall and `headwater check --root .` took 0.61 to 1.21 s. The
//! comparison here reads the consumer declaration and the handful of source
//! files the lock names. Reopen this choice when a lock divergence is found
//! that this comparison misses and `taxonomy resolve --check` reports.
//!
//! **Where it is silent.** Where no lock was read, which is the candidate
//! taxonomy of `taxonomy diff` and `gate`, the caller takes no reading. Where
//! the package the consumer names is not on disk under `.headwater/packages/`,
//! the root carries a lock and no sources, and this rule has nothing to hold
//! the lock to, so it is silent, as [`crate::pin`] is silent where nothing is
//! pinned. That limit means that deleting the whole package directory is not
//! reported here; `taxonomy resolve --check` reports it.
//!
//! **Beside the pin.** Where a digest pin is declared and a vendored file is
//! edited, [`crate::pin`] reports the same edit against the pin and this rule
//! reports it against the lock. The remedies differ: the pin's is to re-vendor
//! and this one's is to resolve. Both findings stand, and the message here
//! names the other one.
//!
//! The rule is about the declaration and not about the prose of a file, so it
//! creates no instance, and it enters the findings list for the reason
//! [`crate::outside_root`] does. It is never cached: the reading is taken on
//! every run by the caller, and every file it hashed joins the read set, so
//! `headwater gate` over a later tree sees an edit to any of them.

use crate::finding::{Finding, Severity};
use crate::instance::Input;
use crate::scope::Scope;
use headwater_resolve::package::{Consumer, CONSUMER, PACKAGES};
use headwater_resolve::roots::Named;
use std::path::Path;

pub const RULE: &str = "taxonomy.lock.stale";

/// The grain of [`RULE`]: a fact about the lock read against the tree, so it
/// creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
///
/// 2: a reordered `bundles:` list is no longer a stale lock, because the
/// bundles apply in name order (#1432).
///
/// 3: a source is hashed in LF form, and a recorded digest that only the raw
/// digest of today's bytes meets passes at `Info` (#2224).
///
/// 4: corpus roots that are not the ones a lock filled into a `{root}` shelf
/// path are a stale lock (#2340, HW-DR-0146).
///
/// 5: a `corpus.namespace` that is not the one the lock records from the
/// declaration, in either direction, is a stale lock (#2579).
///
/// 6: an overlay that is a block of the declaration is hashed on its own, and
/// a selection that changed is reported beside a source file that is gone
/// (#2731).
///
/// 7: a selected agent tool that is not the one the lock records is a stale
/// lock (#2791, HW-DR-0202).
///
/// 8: corpus roots whose identifiers are not the ones the lock records are a
/// stale lock, and a root that only a projection output took counts too
/// (#2842, HW-DR-0207).
pub const VERSION: u32 = 8;

/// Empty: a front-matter schema has no instance to hold this against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// The remedy every finding of this rule names.
const REMEDY: &str = "run `headwater taxonomy resolve` to write the lock from the sources as \
                      they are now, then run `headwater check` again";

/// One source the lock records, and what its bytes hash to now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The path relative to the root, as the lock records it.
    pub path: String,
    /// The digest the lock records for it.
    pub recorded: String,
    /// The digest of its bytes now, in LF form where they are text
    /// ([`headwater_hash::content_digest`]), and `None` where it does not read.
    pub computed: Option<String>,
    /// The digest of its bytes as they stand, where that differs from
    /// `computed`: a text source that holds a `\r\n`. A lock written before
    /// #2224 recorded this form.
    pub raw: Option<String>,
}

/// The lock held against the sources on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stale {
    /// The digest of `.headwater/taxonomy.yml`'s own bytes, where it reads,
    /// because the selection is written there and a gate has to see it move.
    pub declaration: Option<String>,
    /// Every source the lock records, in the lock's order.
    pub sources: Vec<Source>,
    /// Why the selection in `.headwater/taxonomy.yml` is not the one the lock
    /// was resolved from, and `None` where it is.
    pub selection: Option<String>,
    /// Why the corpus roots in `.headwater/taxonomy.yml` are not the roots
    /// the lock filled into its shelf paths and outputs, and `None` where they
    /// are or where the lock filled none.
    pub roots: Option<String>,
    /// Why the `corpus.namespace` in `.headwater/taxonomy.yml` is not the one
    /// the lock records from it, and `None` where the two agree, two absences
    /// included.
    pub namespace: Option<String>,
    /// Why the agent tool that `harness` in `.headwater/taxonomy.yml` selects
    /// is not the one the lock was resolved for, and `None` where it is, or
    /// where the lock records none because no projection names a tool.
    pub harness: Option<String>,
    /// Whether `.headwater/taxonomy.yml` declares a digest pin, so that a
    /// moved vendored file names the pin finding beside this one.
    pub pinned: bool,
    /// A `.headwater/overlay.yml` that the declaration does not name, which
    /// [`crate::overlay_unread`] reports. It is no fact about the lock. It is
    /// here because this reading is the one that has the declaration and the
    /// tree in hand.
    pub unread: Option<headwater_resolve::declared_overlay::Unread>,
    /// Each shelf of the adopter's overlay that names no place under a corpus
    /// root, which [`crate::shelf_unread`] reports. It is here for the reason
    /// that `unread` is.
    pub unread_shelves: Vec<headwater_resolve::unread_shelf::UnreadShelf>,
}

/// What the lock records of the consumer declaration, which is no source of
/// it: each value that a resolve took from there and no source digest holds.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<'a> {
    /// The lock's `corpus_roots`: the roots its shelf paths and outputs were
    /// filled with, each with its identifier, and empty where it filled none.
    pub roots: Named<'a>,
    /// The lock's `corpus_namespace`: the namespace the declaration stated
    /// when the lock was written. A namespace that only the overlay states is
    /// `None` on both sides, and the overlay's own digest holds it.
    pub namespace: Option<&'a str>,
    /// The lock's `harness`: the agent tool it kept projections for, and
    /// `None` where no projection names a tool. Another selection then
    /// resolves to the same lock, so it is no stale lock.
    pub harness: Option<&'a str>,
}

impl Stale {
    /// Take the reading for one tree against the lock's own record: the
    /// package, the version and each source with its digest. It hashes every
    /// source, so a caller takes it once per run and never caches it.
    ///
    /// `taken` is what the lock records of the declaration.
    ///
    /// `None` where the package is not on disk, for the reason the module doc
    /// gives.
    pub fn read(
        root: &Path,
        consumer: &Consumer,
        package: &str,
        version: &str,
        recorded: &[(String, String)],
        taken: Recorded,
    ) -> Option<Stale> {
        let Recorded {
            roots: filled_roots,
            namespace: recorded_namespace,
            harness: recorded_harness,
        } = taken;
        headwater_resolve::package::located(root, &consumer.package)?;
        let declaration = std::fs::read(root.join(CONSUMER))
            .ok()
            .map(|bytes| headwater_hash::digest(&bytes));
        let sources: Vec<Source> = recorded
            .iter()
            .map(|(path, digest)| {
                let (computed, raw) = match hashed(root, path) {
                    Some((computed, raw)) => (Some(computed), raw),
                    None => (None, None),
                };
                Source {
                    path: path.clone(),
                    recorded: digest.clone(),
                    computed,
                    raw,
                }
            })
            .collect();
        // The engine range is held by its own report, and a range this engine
        // is outside is no fact about the lock, so the selection is read
        // without it.
        let consumer = &Consumer {
            engine: None,
            ..consumer.clone()
        };
        let gone = |source: &Source| source.computed.is_none();
        let selection = if sources
            .iter()
            .any(|source| gone(source) && source.path == CONSUMER)
        {
            // A block that is gone is already one finding on the declaration,
            // and it says all that a second one would.
            None
        } else if consumer.package != package || consumer.version != version {
            Some(format!(
                "it takes {} {}, and the lock was resolved from {package} {version}",
                consumer.package, consumer.version
            ))
        } else {
            match headwater_resolve::package::sources(root, consumer).and_then(applied) {
                // A source that does not read is already one finding, and the
                // resolver read the same file again, so the selection waits
                // for the next run.
                Err(_) if sources.iter().any(gone) => None,
                Err(errors) => Some(format!(
                    "the sources it selects do not resolve: {}",
                    errors
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ")
                )),
                Ok(now) => {
                    let now: Vec<&str> = now.iter().map(|source| source.name.as_str()).collect();
                    let then: Vec<&str> = recorded.iter().map(|(path, _)| path.as_str()).collect();
                    (now != then).then(|| {
                        format!(
                            "it selects {} source(s) now, in this order: {}; and the lock was \
                             resolved from {}: {}",
                            now.len(),
                            listed(&now),
                            then.len(),
                            listed(&then)
                        )
                    })
                }
            }
        };
        // Compared in normal form, because that is what the fill wrote: `./docs`
        // and `docs` fill a `{root}` shelf path to one path.
        let normal = |roots: &[String]| -> Vec<String> {
            roots
                .iter()
                .map(|root| headwater_resolve::roots::normal(root))
                .collect()
        };
        let declared = consumer.roots();
        let moved = normal(filled_roots.paths) != normal(declared.paths)
            || filled_roots.ids != declared.ids;
        let roots = (!filled_roots.paths.is_empty() && moved).then(|| {
            format!(
                "it declares the corpus root(s) {}, and the lock was filled from {}, so each \
                 shelf path, output and facet that takes a corpus root still takes the old one",
                declared.listed(),
                filled_roots.listed()
            )
        });
        let declared = consumer
            .namespace
            .as_ref()
            .map(|scalar| scalar.value.text.as_str());
        let namespace = (declared != recorded_namespace).then(|| {
            let now = match declared {
                Some(value) => format!("it states the corpus namespace `{value}`"),
                None => "it states no corpus namespace".to_string(),
            };
            let then = match recorded_namespace {
                Some(value) => format!("the lock was resolved with `{value}` from it"),
                None => "the lock records none from it".to_string(),
            };
            format!("{now}, and {then}")
        });
        let harness = recorded_harness.and_then(|then| {
            use headwater_resolve::tool::{name_of, KEY, UNSELECTED};
            let now = match &consumer.harness {
                Ok(tool) if name_of(*tool) == then => return None,
                Ok(Some(tool)) => format!("it selects the agent tool `{}`", tool.name()),
                Ok(None) => "it selects no agent tool".to_string(),
                Err(why) => format!("its `{KEY}` {why}"),
            };
            Some(match then {
                UNSELECTED => format!("{now}, and the lock was resolved for no selected tool"),
                then => format!("{now}, and the lock was resolved for `{then}`"),
            })
        });
        Some(Stale {
            declaration,
            sources,
            selection,
            roots,
            namespace,
            harness,
            pinned: consumer.digest.is_some(),
            unread: headwater_resolve::declared_overlay::Unread::read(
                root,
                consumer.overlay.as_ref(),
            ),
            unread_shelves: headwater_resolve::unread_shelf::read(root, consumer),
        })
    }

    /// What this reading read, as read-set inputs: the declaration, and each
    /// source under its path from the root. Sorted by path.
    pub fn inputs(&self) -> Vec<Input> {
        let mut out = Vec::new();
        if let Some(digest) = &self.declaration {
            out.push(Input::new(CONSUMER, Some(digest)));
        }
        // The read set keeps the raw digest, as every other read-set input
        // does, so a gate still sees a change of line endings.
        for source in &self.sources {
            out.push(Input::new(
                source.path.clone(),
                source.raw.as_deref().or(source.computed.as_deref()),
            ));
        }
        // Only while it is reported, so a gate sees the file go, and the read
        // set of every other run holds what it held.
        if let Some(unread) = &self.unread {
            out.push(Input::new(
                headwater_resolve::declared_overlay::DEFAULT,
                unread.digest.as_deref(),
            ));
        }
        // A gate compares digests of files. An overlay block has the path of the
        // declaration, which was pushed first, so the stable sort and this
        // dedup keep the digest of the file and drop the digest of the block.
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out.dedup_by(|a, b| a.path == b.path);
        out
    }
}

/// The content digest of one source, where it reads, and its raw digest where
/// that differs. An overlay block is hashed on its own
/// ([`headwater_resolve::declared_overlay::source_bytes`]).
fn hashed(root: &Path, path: &str) -> Option<(String, Option<String>)> {
    headwater_resolve::declared_overlay::source_bytes(root, path).map(|bytes| {
        let computed = headwater_hash::content_digest(&bytes);
        let raw = headwater_hash::digest(&bytes);
        let raw = (raw != computed).then_some(raw);
        (computed, raw)
    })
}

/// The selected sources in the order a resolve applies them, which is the
/// order the lock records: the base, then the bundles in name order, each once
/// every bundle it requires has applied, with the adopter overlay last. This reads each
/// overlay's `requires` and applies no operation.
fn applied(
    selected: Vec<headwater_resolve::Source>,
) -> Result<Vec<headwater_resolve::Source>, Vec<headwater_resolve::ResolveError>> {
    let Some((base, overlays)) = selected.split_first() else {
        return Ok(selected);
    };
    let ordered = headwater_resolve::order::order(overlays)?;
    Ok(std::iter::once(base.clone())
        .chain(ordered.order.iter().map(|index| overlays[*index].clone()))
        .collect())
}

/// A source as a message names it. The path of the declaration names its
/// `overlay` block, because the declaration as a whole is no source.
fn named(path: &str) -> String {
    match path == CONSUMER {
        true => format!("the `overlay` block of `{CONSUMER}`"),
        false => format!("`{path}`"),
    }
}

fn listed(paths: &[&str]) -> String {
    match paths.is_empty() {
        true => "none".to_string(),
        false => paths
            .iter()
            .map(|path| named(path))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// One error on each source whose bytes moved or that is gone, and one on the
/// consumer declaration where the selection moved. A source whose recorded
/// digest is the raw digest of today's bytes, the form a lock written before
/// #2224 holds, passes with one `Info` that names the resolve as the remedy:
/// the lock has no `--fix` patch.
pub fn findings(stale: Option<&Stale>) -> Vec<Finding> {
    let Some(stale) = stale else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for source in &stale.sources {
        if source.computed.as_deref() == Some(source.recorded.as_str()) {
            continue;
        }
        if source.raw.as_deref() == Some(source.recorded.as_str()) {
            out.push(Finding {
                severity: Severity::Info,
                ..finding(
                    source.path.clone(),
                    format!(
                        "`.headwater/taxonomy.lock` records the digest of `{}` in the earlier \
                         form, which hashed its CRLF line endings as they stand; the bytes are \
                         the ones the lock was resolved from, and this engine now hashes a \
                         source in LF form",
                        source.path
                    ),
                )
            });
            continue;
        }
        let what = match &source.computed {
            Some(computed) => format!(
                "{} hashes to {computed}, and `.headwater/taxonomy.lock` was resolved from \
                 bytes that hash to {}",
                named(&source.path),
                source.recorded
            ),
            None if source.path == CONSUMER => format!(
                "`{CONSUMER}` holds no `overlay` block now, and `.headwater/taxonomy.lock` was \
                 resolved from one, at {}",
                source.recorded
            ),
            None => format!(
                "`{}` is a source `.headwater/taxonomy.lock` was resolved from, at {}, and it \
                 does not read now (no digest)",
                source.path, source.recorded
            ),
        };
        let pin = if stale.pinned && source.path.starts_with(&format!("{PACKAGES}/")) {
            "; `taxonomy.pin.diverged` reports the same edit against the digest pin, and its \
             remedy is to re-vendor"
        } else {
            ""
        };
        out.push(finding(
            source.path.clone(),
            format!("{what}, so no check reads this edit yet{pin}"),
        ));
    }
    if let Some(why) = &stale.selection {
        out.push(finding(
            CONSUMER.to_string(),
            format!(
                "`{CONSUMER}` no longer selects what `.headwater/taxonomy.lock` was resolved \
                 from: {why}"
            ),
        ));
    }
    for why in [&stale.roots, &stale.namespace, &stale.harness]
        .into_iter()
        .flatten()
    {
        out.push(finding(
            CONSUMER.to_string(),
            format!("`{CONSUMER}` no longer matches `.headwater/taxonomy.lock`: {why}"),
        ));
    }
    out
}

fn finding(path: String, message: String) -> Finding {
    Finding {
        rule: RULE,
        severity: Severity::Error,
        obligation: None,
        path,
        line: 0,
        column: 0,
        message,
        remediation: REMEDY.to_string(),
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #2528: a root is listed as a reader sees it, and the repository root
    /// is `.`, whether the declaration gave it or an older lock recorded it.
    #[test]
    fn the_repository_root_is_listed_as_a_dot() {
        let roots = [String::new(), "docs".to_string(), ".".to_string()];
        let named = Named {
            paths: &roots,
            ids: &[],
        };
        assert_eq!(named.listed(), "`.`, `docs`, `.`");
    }

    fn source(path: &str, recorded: &str, computed: Option<&str>) -> Source {
        Source {
            path: path.to_string(),
            recorded: recorded.to_string(),
            computed: computed.map(str::to_string),
            raw: None,
        }
    }

    fn stale(sources: Vec<Source>, selection: Option<&str>, pinned: bool) -> Stale {
        Stale {
            declaration: Some("sha256:decl".to_string()),
            sources,
            selection: selection.map(str::to_string),
            roots: None,
            namespace: None,
            harness: None,
            pinned,
            unread: None,
            unread_shelves: Vec::new(),
        }
    }

    #[test]
    fn a_lock_its_sources_hash_to_is_silent() {
        let reading = stale(
            vec![source(
                ".headwater/overlay.yml",
                "sha256:a",
                Some("sha256:a"),
            )],
            None,
            false,
        );
        assert!(findings(Some(&reading)).is_empty());
        assert!(findings(None).is_empty());
    }

    /// A recorded digest that is the raw digest of today's CRLF bytes passes
    /// at `Info`, and the read set keeps the raw digest (#2224).
    #[test]
    fn a_digest_in_the_earlier_form_passes_at_info() {
        let mut legacy = source(".headwater/overlay.yml", "sha256:raw", Some("sha256:lf"));
        legacy.raw = Some("sha256:raw".to_string());
        let reading = stale(vec![legacy], None, false);
        let found = findings(Some(&reading));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Info);
        assert!(found[0].remediation.contains("headwater taxonomy resolve"));
        let inputs = reading.inputs();
        assert!(inputs
            .iter()
            .any(|input| input.path == ".headwater/overlay.yml"
                && input.digest.as_deref() == Some("sha256:raw")));
    }

    /// A gate compares digests of files, so the digest of an overlay block is no
    /// input, and the declaration is one input under its own (#2731).
    #[test]
    fn an_overlay_block_is_no_input_beside_its_declaration() {
        let block = source(CONSUMER, "sha256:block", Some("sha256:block"));
        let inputs = stale(vec![block], None, false).inputs();
        let read: Vec<_> = inputs
            .iter()
            .map(|input| (input.path.as_str(), input.digest.as_deref()))
            .collect();
        assert_eq!(read, [(CONSUMER, Some("sha256:decl"))]);
    }

    #[test]
    fn a_moved_source_is_an_error_on_it_that_names_both_digests_and_the_verb() {
        let reading = stale(
            vec![
                source(
                    ".headwater/packages/p/taxonomy.yml",
                    "sha256:p",
                    Some("sha256:p"),
                ),
                source(".headwater/overlay.yml", "sha256:then", Some("sha256:now")),
            ],
            None,
            false,
        );
        let found = findings(Some(&reading));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, RULE);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].path, ".headwater/overlay.yml");
        for needle in ["sha256:then", "sha256:now"] {
            assert!(found[0].message.contains(needle), "{}", found[0].message);
        }
        assert!(found[0].remediation.contains("headwater taxonomy resolve"));
        assert!(!found[0].message.contains("pin"), "{}", found[0].message);
    }

    #[test]
    fn a_missing_source_is_an_error_with_no_computed_digest() {
        let reading = stale(
            vec![source(".headwater/overlay.yml", "sha256:then", None)],
            None,
            false,
        );
        let found = findings(Some(&reading));
        assert_eq!(found.len(), 1);
        assert!(
            found[0].message.contains("no digest"),
            "{}",
            found[0].message
        );
    }

    #[test]
    fn a_moved_vendored_file_under_a_pin_names_the_pin_finding() {
        let vendored = ".headwater/packages/p/taxonomy.yml";
        let pinned = stale(
            vec![source(vendored, "sha256:then", Some("sha256:now"))],
            None,
            true,
        );
        let found = findings(Some(&pinned));
        assert!(
            found[0].message.contains("taxonomy.pin.diverged"),
            "{}",
            found[0].message
        );
        let overlay = stale(
            vec![source(
                ".headwater/overlay.yml",
                "sha256:then",
                Some("sha256:now"),
            )],
            None,
            true,
        );
        assert!(!findings(Some(&overlay))[0].message.contains("pin.diverged"));
    }

    #[test]
    fn a_moved_selection_is_an_error_on_the_consumer_declaration() {
        let reading = stale(Vec::new(), Some("it selects one source now"), false);
        let found = findings(Some(&reading));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, CONSUMER);
        assert!(found[0].message.contains("it selects one source now"));
    }

    /// This repository's own selection, reversed, read against its committed
    /// lock: the order of `bundles:` is not part of a lock's identity (owner
    /// ruling of 2026-09-30 on #1432), so no order of the list is a stale lock.
    #[test]
    fn a_reordered_selection_is_not_a_stale_lock() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("the repository root");
        let consumer =
            headwater_resolve::package::consumer(&root).expect("this repository's consumer");
        let text = std::fs::read_to_string(root.join(".headwater/taxonomy.lock"))
            .expect("this repository commits its lock");
        let lock = headwater_lock::read(&text).expect("the lock reads");
        let recorded: Vec<(String, String)> = lock
            .sources
            .iter()
            .map(|source| (source.path.clone(), source.digest.clone()))
            .collect();
        let mut reversed = consumer.clone();
        reversed.bundles.reverse();
        assert_ne!(
            reversed.bundles, consumer.bundles,
            "the selection has an order to reverse"
        );
        for trial in [&consumer, &reversed] {
            let reading = Stale::read(
                &root,
                trial,
                &lock.package,
                &lock.version,
                &recorded,
                Recorded {
                    roots: lock.roots(),
                    namespace: lock.corpus_namespace.as_deref(),
                    harness: lock.harness.as_deref(),
                },
            )
            .expect("the package is vendored");
            assert_eq!(reading.selection, None, "bundles {:?}", trial.bundles);
        }
    }

    /// The selected agent tool is held against the one the lock records, in
    /// both directions, and against nothing where the lock records none.
    #[test]
    fn a_moved_agent_tool_is_stale_where_the_lock_records_one() {
        use headwater_resolve::tool::Tool;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("the repository root");
        let mut consumer =
            headwater_resolve::package::consumer(&root).expect("this repository's consumer");
        for (now, then, says) in [
            (Ok(Some(Tool::Codex)), None, None),
            (Err("holds `x`".to_string()), None, None),
            (Ok(None), Some("unselected"), None),
            (Ok(Some(Tool::Codex)), Some("codex"), None),
            (
                Ok(Some(Tool::Codex)),
                Some("unselected"),
                Some("it selects the agent tool `codex`, and the lock was resolved for no selected tool"),
            ),
            (
                Ok(None),
                Some("codex"),
                Some("it selects no agent tool, and the lock was resolved for `codex`"),
            ),
            (
                Err("holds `x`".to_string()),
                Some("codex"),
                Some("its `harness` holds `x`, and the lock was resolved for `codex`"),
            ),
        ] {
            consumer.harness = now;
            let reading = Stale::read(
                &root,
                &consumer,
                &consumer.package,
                &consumer.version,
                &[],
                Recorded {
                    roots: Named::default(),
                    namespace: None,
                    harness: then,
                },
            )
            .expect("the package is vendored");
            assert_eq!(reading.harness.as_deref(), says, "{:?}", consumer.harness);
            let reported = findings(Some(&reading))
                .iter()
                .any(|found| found.message.contains("agent tool") || found.message.contains("`x`"));
            assert_eq!(reported, says.is_some(), "{:?}", consumer.harness);
        }
    }

    #[test]
    fn the_inputs_are_the_declaration_and_every_source() {
        let reading = stale(
            vec![
                source(".headwater/overlay.yml", "sha256:a", Some("sha256:b")),
                source(".headwater/gone.yml", "sha256:c", None),
            ],
            None,
            false,
        );
        let inputs = reading.inputs();
        let paths: Vec<&str> = inputs.iter().map(|input| input.path.as_str()).collect();
        assert_eq!(
            paths,
            [".headwater/gone.yml", ".headwater/overlay.yml", CONSUMER]
        );
        assert_eq!(inputs[1].digest.as_deref(), Some("sha256:b"));
        assert_eq!(inputs[0].digest, None);
    }
}
