// SPDX-License-Identifier: Apache-2.0
//! The reader of a live `harvests` entry: a corpus in the same repository,
//! read from the tree.
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! decides the form, and `headwater_import::harvest` parses it. The reader is
//! here because it loads a sibling corpus, and this crate is where a
//! [`crate::Session`] and the export emitter meet.
//!
//! # What a load reads, and what it does not
//!
//! [`over`] runs on every load of a corpus that declares a live entry. For
//! each entry it reads one file of the sibling, `.headwater/taxonomy.lock`,
//! and takes two things from it: the identifier schemes, and whether the lock
//! declares the named export. The resolver it builds, a [`Sibling`], binds an
//! identifier that one of those schemes admits, and it reads no document. So
//! `headwater route` and every other read verb pay one lock for each sibling,
//! and one call to git for the top level, and derive nothing.
//!
//! The second reading is [`derive`]: load the sibling as a session, emit the
//! named export in process, and say which identities it carries. The load
//! does not call it. It hands it to the check layer inside each
//! [`headwater_check::harvest_live::Live`], and `headwater_check::run` is the
//! one caller (the parent ruling of 2026-12-04 on #2219).
//!
//! # A sibling that does not resolve
//!
//! Every failure is a resolver that binds nothing and says why, as an unread
//! pin is, and the check layer reports the entry by name. The cases at load:
//! the tier is in no git work tree, the `corpus` path leaves the git top
//! level, the sibling's lock is absent or broken, or it declares no export of
//! the name. The engine does not fall back to `--root` where there is no work
//! tree. Two siblings cannot both be under one of their own roots, so a
//! fallback would answer a different question and say nothing.
//!
//! # A cycle
//!
//! Before any lock is read, [`over`] walks the `harvests` blocks from this
//! corpus outward through the live entries. An entry whose walk returns to
//! this corpus is on a cycle. It binds nothing, and the check layer names
//! every corpus on the way round.

use headwater_check::harvest::Harvest;
use headwater_check::harvest_live::{Derive, Derived, Live, State};
use headwater_graph::anchors::{Binding, Resolver, Revision};
use headwater_import::harvest::Live as Declared;
use headwater_meta::identifier::Template;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A resolver over the identifier schemes of one sibling corpus.
pub struct Sibling {
    /// The name an anchor kind names it by.
    resolver: String,
    /// The entry, as a message names it.
    named: String,
    /// Every identifier scheme the sibling's lock declares and this engine
    /// can read.
    schemes: Vec<Template>,
    /// Why this resolver binds nothing. Every string is refused with it.
    unavailable: Option<String>,
}

impl Resolver for Sibling {
    fn name(&self) -> &str {
        &self.resolver
    }

    fn resolve(&self, raw: &str) -> Binding {
        if let Some(why) = &self.unavailable {
            return Binding::Unresolved(why.clone());
        }
        let id = raw.trim();
        if id.is_empty() {
            return Binding::Unresolved("an empty anchor names nothing".to_string());
        }
        if self.schemes.iter().any(|scheme| scheme.admits(id)) {
            // No revision. The export is not derived at load, so nothing here
            // can say what the document is at, and `harvest.live.outside_export`
            // reads the sibling again on every run instead.
            return Binding::Resolved {
                matched: vec![id.to_string()],
                normalized: id.to_string(),
                excluded_by: None,
                revision: Revision::known(None),
            };
        }
        Binding::Unresolved(format!(
            "{} admits no identifier `{id}`: no identifier scheme of that corpus spells it",
            self.named
        ))
    }
}

/// The entry as a finding names it: its name, its corpus and its export.
fn named(entry: &Declared) -> String {
    format!(
        "the live corpus `{}` at `{}` (export `{}`)",
        entry.name, entry.corpus, entry.export
    )
}

/// The resolver and the reading of every live entry, in declaration order.
///
/// A corpus that declares no live entry pays nothing here, and git is not
/// called.
pub fn over(root: &Path, entries: &[Declared]) -> Vec<(Sibling, Harvest)> {
    if entries.is_empty() {
        return Vec::new();
    }
    let top = headwater_vcs::toplevel(root)
        .ok()
        .and_then(|top| top.canonicalize().ok());
    let here = root.canonicalize().ok();
    entries
        .iter()
        .map(|entry| {
            let (schemes, beside, state) = match (&top, &here) {
                (Some(top), Some(here)) => open(top, here, entry),
                _ => (
                    Vec::new(),
                    None,
                    State::Unread(format!(
                        "`{}` is in no git work tree. `harvests.{}.corpus` is a path from the \
                         git top level, so without one nothing says where `{}` is, and the \
                         engine does not read it against `--root` instead",
                        root.display(),
                        entry.name,
                        entry.corpus
                    )),
                ),
            };
            let unavailable = match &state {
                State::Bound(_) => None,
                State::Unread(why) => Some(format!("{} binds nothing: {why}", named(entry))),
                State::Cycle(corpora) => Some(format!(
                    "{} binds nothing: it is on a cycle of live entries through {}",
                    named(entry),
                    corpora
                        .iter()
                        .map(|corpus| format!("`{corpus}`"))
                        .collect::<Vec<_>>()
                        .join(" and ")
                )),
            };
            (
                Sibling {
                    resolver: entry.resolver.clone(),
                    named: named(entry),
                    schemes,
                    unavailable,
                },
                Harvest {
                    name: entry.name.clone(),
                    at: entry.corpus.clone(),
                    digest: None,
                    unread: None,
                    legacy: None,
                    schemes: None,
                    live: Some(Live {
                        corpus: entry.corpus.clone(),
                        export: entry.export.clone(),
                        resolver: entry.resolver.clone(),
                        beside,
                        state,
                    }),
                },
            )
        })
        .collect()
}

/// The first reading of one entry: where the sibling is, whether it is on a
/// cycle, and what its lock declares.
fn open(top: &Path, here: &Path, entry: &Declared) -> (Vec<Template>, Option<String>, State) {
    let unread = |why: String| (Vec::new(), None, State::Unread(why));
    // A resolver reads repository content and nothing else, so a path that
    // leaves the git top level is not read. The test is the one a pinned `at`
    // takes, over the top level in place of the root.
    if !headwater_import::contained(top, &entry.corpus) {
        return unread(format!(
            "`harvests.{}.corpus` is `{}`, and a live entry reads a corpus under the git top \
             level `{}`: write the path from there, with no `..` segment and no symlink that \
             leads out of it",
            entry.name,
            entry.corpus,
            top.display()
        ));
    }
    let joined = top.join(&entry.corpus);
    let sibling = joined.canonicalize().unwrap_or(joined);
    let beside = sibling
        .strip_prefix(here)
        .ok()
        .filter(|under| !under.as_os_str().is_empty())
        .map(spelled);

    if let Some(corpora) = cycle(top, here, &sibling) {
        return (Vec::new(), beside, State::Cycle(corpora));
    }

    let lock = match headwater_lock::at(&sibling) {
        Ok(lock) => lock,
        Err(error) => {
            // On one line. The error of an empty lock ends in a line break,
            // which the report would print inside the sentence.
            return unread(format!(
                "the lock of the corpus `{}` did not read: {}",
                entry.corpus,
                crate::corpora::one_line(&error.to_string())
            ));
        }
    };
    match headwater_generate::Projections::read(&lock.taxonomy) {
        Ok(projections) => {
            if let Some(why) = undeclared(&projections, entry) {
                return unread(why);
            }
        }
        Err(errors) => {
            return unread(format!(
                "the projections of the corpus `{}` did not read: {}",
                entry.corpus,
                errors
                    .iter()
                    .map(|error| error.to_string())
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
    }
    let root = sibling.clone();
    let export = entry.export.clone();
    let corpus = entry.corpus.clone();
    let derive: Derive = Arc::new(move || derive(&root, &corpus, &export));
    (schemes(&lock.taxonomy), beside, State::Bound(derive))
}

/// Why the sibling declares no export of the name the entry gives, or `None`
/// where it declares one.
fn undeclared(projections: &headwater_generate::Projections, entry: &Declared) -> Option<String> {
    if projections.profile(&entry.export).is_some() {
        return None;
    }
    Some(match projections.profiles.is_empty() {
        true => format!(
            "the corpus `{}` declares no export, so it declares none called `{}`",
            entry.corpus, entry.export
        ),
        false => format!(
            "the corpus `{}` declares no export called `{}`. It declares {}",
            entry.corpus,
            entry.export,
            projections
                .profiles
                .iter()
                .map(|profile| format!("`{}`", profile.name))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    })
}

/// Every identifier scheme a resolved taxonomy declares, as a template. A
/// scheme whose pattern does not read is passed over: it admits nothing in
/// the sibling either, and the sibling's own check reports it.
fn schemes(taxonomy: &headwater_yaml::Mapping) -> Vec<Template> {
    crate::corpora::schemes(taxonomy)
        .iter()
        .filter_map(|scheme| Template::parse(&scheme.pattern, &scheme.namespace).ok())
        .collect()
}

/// A path with `/` separators, as a declaration and a finding write one.
pub(crate) fn spelled(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// A corpus root as a path from the git top level, and `.` for the top level
/// itself.
pub(crate) fn from_top(top: &Path, corpus: &Path) -> String {
    match corpus.strip_prefix(top) {
        Ok(under) if under.as_os_str().is_empty() => ".".to_string(),
        Ok(under) => spelled(under),
        Err(_) => corpus.display().to_string(),
    }
}

/// Every corpus on the cycle that the entry into `sibling` closes, in reading
/// order from `here`, or `None` where the walk from `sibling` through the
/// live entries never returns to `here`.
///
/// The walk reads declarations and nothing else. A declaration that does not
/// read ends its branch: that corpus reads nobody as far as this walk can
/// tell, and its own check reports the declaration.
fn cycle(top: &Path, here: &Path, sibling: &Path) -> Option<Vec<String>> {
    fn walk(top: &Path, here: &Path, at: &Path, path: &mut Vec<PathBuf>) -> bool {
        if at == here {
            return true;
        }
        if path.iter().any(|seen| seen == at) {
            return false;
        }
        path.push(at.to_path_buf());
        let entries = headwater_import::harvest::entries(at)
            .map(|entries| entries.live)
            .unwrap_or_default();
        for entry in entries {
            if !headwater_import::contained(top, &entry.corpus) {
                continue;
            }
            let joined = top.join(&entry.corpus);
            let next = joined.canonicalize().unwrap_or(joined);
            if walk(top, here, &next, path) {
                return true;
            }
        }
        path.pop();
        false
    }
    let mut path = Vec::new();
    if !walk(top, here, sibling, &mut path) {
        return None;
    }
    let mut corpora = vec![from_top(top, here)];
    corpora.extend(path.iter().map(|corpus| from_top(top, corpus)));
    Some(corpora)
}

/// How many times this process has started to derive an export.
static DERIVATIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The number of exports this process has started to derive, counted from 0.
///
/// A load derives none, and a check run derives one for each live entry that
/// resolved. A test reads the count to hold that: a load that derived an
/// export and discarded the answer would change no verdict and no output, so
/// nothing else can see it.
pub fn derivations() -> usize {
    DERIVATIONS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The second reading: load the sibling, derive the named export in process,
/// and say what it carries and what the sibling holds.
///
/// The load of the sibling builds the sibling's own live resolvers from locks
/// and derives nothing, so this does not recurse.
fn derive(root: &Path, corpus: &str, export: &str) -> Result<Derived, String> {
    DERIVATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let session = crate::Session::open(root)
        .map_err(|error| format!("the corpus `{corpus}` did not load: {error}"))?;
    let projections = headwater_generate::Projections::read(&session.bound.taxonomy)
        .map_err(|_| format!("the projections of the corpus `{corpus}` did not read"))?;
    let profile = projections
        .profile(export)
        .ok_or_else(|| format!("the corpus `{corpus}` declares no export called `{export}`"))?;
    let emission = headwater_generate::export::emit_from(
        &session.surface(),
        profile,
        headwater_generate::Emitter::Json,
        None,
        &headwater_generate::export::Source::of_lock(
            session.lock_file(),
            headwater_generate::export::Stated::Absent(
                "a live `harvests` entry derived this export in process, and it is stored \
                 nowhere"
                    .to_string(),
            ),
        ),
    )
    .map_err(|refusal| {
        format!(
            "the export `{export}` of the corpus `{corpus}` was not derived: {}",
            refusal.reason()
        )
    })?;
    let (digest, carried) =
        headwater_import::harvest::carried(emission.bytes.as_bytes()).map_err(|why| {
            format!("the export `{export}` of the corpus `{corpus}` did not read: {why}")
        })?;
    let index = &session.graph.index;
    let held = index
        .typed
        .iter()
        .chain(&index.untyped)
        .map(|node| node.id.clone())
        .collect();
    Ok(Derived {
        digest,
        carried,
        held,
    })
}
