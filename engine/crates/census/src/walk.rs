// SPDX-License-Identifier: Apache-2.0
//! The walk over a corpus root.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) puts
//! this on the correctness-root list and states the failure precisely: "every
//! coverage guarantee (OB-COV-1..3) assumes that the walk enumerates the corpus
//! root correctly. A glob or symlink bug quietly shrinks the denominator, which
//! is the exact failure that the census exists to prevent."
//!
//! A shrunk denominator produces a *green* run. Nothing downstream can detect
//! it, because a file that the walk never yielded has no row, no finding, and no
//! absence to notice. So the rules below are stated rather than implied, and the
//! fixture tree under `fixtures/walk/` holds one case for each.
//!
//! # The rules
//!
//! - **Every file under the root yields exactly one entry.** A directory yields
//!   none, because a directory is not a file; the walk descends into it, with
//!   the one exception that the cache rule below states.
//! - **A symlink is never followed, and it yields an entry of its own.** To
//!   follow one either duplicates a file that is already in the denominator, or
//!   leaves the root entirely, or loops. All three corrupt the count, and the
//!   third does not terminate. The entry records where the link pointed, so the
//!   census reports the link rather than hiding it.
//! - **A declared exclusion does not stop the walk.** An excluded file still
//!   yields an entry, carrying the rule that excluded it.
//!   [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) states
//!   the reason under a different mechanism: "no threshold ever converts an
//!   accounting into a silence". A subtree that vanishes from the walk is that
//!   conversion, whatever the reason for it was.
//! - **The cache folder of the repository is part of no corpus root.** The
//!   engine writes [`CACHE_DIR`], and it may delete it. Its files gave a second
//!   run over one tree another count and another digest (#2916), and
//!   [HW-DR-0006](../../../../docs/decisions/0006-where-the-corpus-graph-lives-at-rest.md)
//!   says that a run with the cache and a run without it print the same bytes.
//!   A declared exclusion is no remedy, because an excluded file is an entry.
//!   The rule is for that one folder: a file or a symlink at the path, a folder
//!   of that name elsewhere, and a walk whose root is the folder or is below it
//!   are read as everything else is.
//! - **Order is the path, in bytes.** Two runs over one tree report identically,
//!   which is what makes a recorded census a fixture rather than a diff.
//! - **A directory the walk cannot read yields an entry for the directory.** The
//!   files under it are lost, and an entry is the only place that can say so.

use headwater_meta::pattern::Pattern;
use headwater_resolve::containment::{physical, settled};
use std::path::{Path, PathBuf};

/// The folder of the repository that the engine keeps its caches in, relative
/// to the repository root. It is part of no corpus root (#2916).
pub const CACHE_DIR: &str = ".headwater/cache";

/// Whether `path` is `folder` or is below it, by name alone.
fn at_or_below(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The corpus roots, and what the corpus declares outside itself.
#[derive(Clone, Debug)]
pub struct Corpus {
    /// The repository root on disk. Every path a census reports is relative to
    /// it, because a shelf pattern is written that way and a finding is read
    /// that way.
    pub base: PathBuf,
    /// The corpus roots, relative to `base`, with `/` separators. A repository
    /// is one corpus, and its declaration may list several roots that do not
    /// overlap (#2105). The walk reads each one, and every rule reads the one
    /// census it yields.
    pub roots: Vec<String>,
    /// The identifier of each of `roots`, in that order, and empty where the
    /// declaration gives none (HW-DR-0207). The walk reads none of it. It
    /// travels here for the reason `sites` does: a `governs` target can name a
    /// root by its identifier.
    pub root_ids: Vec<String>,
    pub exclusions: Vec<Exclusion>,
    /// How a site builder reads the links and the anchors of each declared
    /// directory, from `corpus.sites` (HW-DR-0179). The walk reads none of it.
    /// It travels here so that every verb that builds a graph from this
    /// corpus binds a link one way, and it is empty where nothing is declared.
    pub sites: Vec<headwater_resolve::sites::Site>,
}

/// A path that the corpus declares is not corpus content, and why.
///
/// The reason is required and it is prose. An exclusion with no reason is a
/// silent pass with a configuration file in front of it.
#[derive(Clone, Debug)]
pub struct Exclusion {
    pub pattern: Pattern,
    pub reason: String,
}

impl Exclusion {
    pub fn new(pattern: &str, reason: &str) -> Self {
        Self {
            pattern: Pattern::new(pattern),
            reason: reason.to_string(),
        }
    }
}

impl Corpus {
    /// The corpus under one root, which is what a scoped walk of one
    /// directory reads as well.
    pub fn new(base: impl Into<PathBuf>, root: &str) -> Self {
        Self::rooted(base, &[root])
    }

    /// The corpus under each of `roots`.
    ///
    /// Each root is held in its normal form, so `.`, `./` and the empty
    /// string are one root, the repository root, and `docs/` and `./docs` are
    /// `docs` (#2528). A consumer declaration arrives in that form already.
    /// A caller that names a root of its own gets the same corpus for every
    /// spelling of it.
    pub fn rooted(base: impl Into<PathBuf>, roots: &[impl AsRef<str>]) -> Self {
        Self {
            base: base.into(),
            roots: roots
                .iter()
                .map(|root| headwater_resolve::roots::normal(root.as_ref()))
                .collect(),
            root_ids: Vec::new(),
            exclusions: Vec::new(),
            sites: Vec::new(),
        }
    }

    pub fn excluding(mut self, exclusions: Vec<Exclusion>) -> Self {
        self.exclusions = exclusions;
        self
    }

    /// This corpus with the sites a consumer declaration names
    /// (HW-DR-0179).
    pub fn sited(mut self, sites: Vec<headwater_resolve::sites::Site>) -> Self {
        self.sites = sites;
        self
    }

    /// This corpus with the identifiers its declaration gives the roots, in the
    /// order of the roots.
    pub fn identified(mut self, ids: Vec<String>) -> Self {
        self.root_ids = ids;
        self
    }

    /// The corpus a consumer declaration describes: its roots, and each
    /// exclusion with the reason it states.
    ///
    /// The pairs come from `headwater_resolve::Consumer`, and they arrive as
    /// pairs rather than as a type so that the walker keeps no dependency on
    /// the resolver. What the census needs from a consumer declaration is two
    /// strings per exclusion, and the reason is not optional: an exclusion with
    /// none is a silent pass with a configuration file in front of it.
    pub fn declared(
        base: impl Into<PathBuf>,
        roots: &[String],
        exclusions: &[(String, String)],
    ) -> Self {
        Self::rooted(base, roots).excluding(
            exclusions
                .iter()
                .map(|(path, reason)| Exclusion::new(path, reason))
                .collect(),
        )
    }

    fn exclusion_for(&self, path: &str) -> Option<&Exclusion> {
        self.exclusions
            .iter()
            .find(|exclusion| exclusion.pattern.matches(path))
    }

    /// Where `path` falls in this corpus, decided by name alone.
    ///
    /// [#319](https://github.com/headwater-ai/headwater/issues/319): the walk
    /// above answers this question for every file it finds, one entry at a
    /// time, and only for a file that is there to find. A write-time hook asks
    /// the same question of a path that does not exist yet — that is the one
    /// case the walk never reaches — and until this method existed, nothing in
    /// the engine could answer, so a hook read `.headwater/corpus.json` and
    /// matched the exclusion patterns itself, in a second language. This is
    /// [`Exclusion::pattern`] deciding both callers now.
    ///
    /// `path` may be absolute (on disk, under [`Corpus::base`]) or relative to
    /// the repository root; either form normalizes to the same answer.
    pub fn classify(&self, path: &Path) -> Classification {
        let Some(relative) = self.locate(path) else {
            return Classification::Unclassifiable;
        };
        // The repository root holds every path of the repository, and it is
        // the empty string, which no path opens with `/` after. The cache
        // folder is part of no root but one that is itself in it.
        let in_cache = at_or_below(&relative, CACHE_DIR);
        let under_root = self.roots.iter().any(|root| {
            (root.is_empty() || at_or_below(&relative, root))
                && (!in_cache || at_or_below(root, CACHE_DIR))
        });
        if !under_root {
            return Classification::Outside;
        }
        match self.exclusion_for(&relative) {
            Some(exclusion) => Classification::Excluded(exclusion.pattern.source().to_string()),
            None => Classification::Corpus,
        }
    }

    /// `path`, relative to [`Corpus::base`] and written with `/` — or `None`
    /// where it names somewhere this repository has no way to express as one:
    /// outside `base` on disk, or a relative path whose `..` climbs above it.
    ///
    /// This never touches the filesystem. It reasons about the path as
    /// written, which is what lets it answer for a path with no file behind
    /// it.
    fn locate(&self, path: &Path) -> Option<String> {
        relative(&self.base, path)
    }
}

/// `path`, relative to the repository root `base` and written with `/`, or
/// `None` where it leaves the repository: an absolute path outside `base`, a
/// relative path whose `..` climbs above it, or a segment that is not UTF-8.
///
/// This is the one reading of a typed path against a repository.
/// [`Corpus::classify`] reads it, and so does every verb that finds a document
/// by a path a shell or an editor spelled: `./x`, `a/../x` and `<base>/x` all
/// come back as `x` ([#1227](https://github.com/headwater-ai/headwater/issues/1227)).
/// A relative path is read against `base`, never against the working
/// directory of the process. An absolute path is compared with `base` as
/// written, so a caller that holds a relative `base` makes it absolute first.
///
/// It never touches the filesystem, so it answers for a path with no file
/// behind it, and a `..` is lexical: `link/..` is the directory `link` sits
/// in, whatever `link` points at.
pub fn relative(base: &Path, path: &Path) -> Option<String> {
    let path = match path.is_absolute() {
        true => path.strip_prefix(base).ok()?,
        false => path,
    };
    let mut segments: Vec<&str> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(segment) => segments.push(segment.to_str()?),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                segments.pop()?;
            }
            std::path::Component::RootDir | std::path::Component::Prefix(_) => return None,
        }
    }
    Some(segments.join("/"))
}

/// A path as a reader typed it, relative to the repository root `root` and
/// written with `/`, or `None` where it leaves the repository.
///
/// [`relative`] does the reading, and this adds the root an absolute target is
/// compared with. A root such as `.` is relative, so an absolute target is
/// stripped against the root made absolute first. Where that misses, the
/// leading parts of the target that exist on disk are made canonical, and each
/// one that is the canonical root can stand for the root. So a target typed
/// through a symlinked directory (a home directory, a temporary directory)
/// still finds a root reached the other way, with or without a file at the
/// target ([#1334](https://github.com/headwater-ai/headwater/issues/1334)).
/// The part of the target below that point is read lexically, as the first
/// read reads it, so a symlink below the root is not followed here, and
/// [`within`] is the reading that refuses one that leads out. The shortest
/// such part whose remainder stays under it stands for the root: a path that
/// leaves the root with `..` and comes back in (`root/../root/x`) names the
/// root twice, and only the longer of the two keeps `x` inside. Where no
/// leading part is the root, as for a link outside the root that leads into a
/// directory under it, the longest leading part that exists is made
/// canonical, the rest is joined back on, and the result is compared with the
/// canonical root. That last read answers with or without a file at the
/// target, and it is the only one that follows a link to a place below the
/// root. A root that cannot be made canonical, and a target none of these
/// reads place under the root, keep the first answer. A relative target is
/// read against `root` and never against the working directory of the
/// process.
pub fn typed(root: &Path, target: &str) -> Option<String> {
    let path = Path::new(target);
    if !path.is_absolute() {
        return relative(root, path);
    }
    let absolute_root = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    relative(&absolute_root, path).or_else(|| {
        let canonical_root = root.canonicalize().ok()?;
        let roots: Vec<&Path> = path
            .ancestors()
            .filter(|at| at.canonicalize().is_ok_and(|at| at == canonical_root))
            .collect();
        roots
            .into_iter()
            .rev()
            .find_map(|at| relative(at, path))
            .or_else(|| {
                let (at, canonical) = path
                    .ancestors()
                    .find_map(|at| at.canonicalize().ok().map(|canonical| (at, canonical)))?;
                let rest = path.strip_prefix(at).ok()?;
                relative(&canonical_root, &canonical.join(rest))
            })
    })
}

/// [`typed`], and `None` as well where the path passes through a symlink that
/// leads out of the repository
/// ([#1249](https://github.com/headwater-ai/headwater/issues/1249)).
///
/// [`typed`] is lexical, so `link/x.md` stays in the repository whatever
/// `link` points at. This is the reading a refusal takes: a reader who asks
/// about `link/x.md` is asking about a file somewhere else on the host, and
/// "outside this repository" is the true answer. A lookup of a census row
/// reads [`typed`] and not this, so a document row that is itself a symlink
/// still answers as the row the walk recorded.
///
/// A corpus root is the one symlink the walk follows: [`walk`] reads the
/// directory each of `corpus_roots` names, wherever it leads. So a path under
/// a corpus root stays inside when it lands under where that root leads,
/// and a new document under a linked corpus root is a path of the corpus, as
/// it will be once the walk reads it. A symlink below the corpus root is not
/// followed, and one that leads out still makes the path outside. The
/// consumer declaration refuses a corpus root that leads out of the
/// repository (HW-DR-0141), so a linked corpus root that reaches the walk
/// leads to a directory inside it.
///
/// It reads the filesystem: every symlink along the path is followed, one
/// that dangles as well, and where the path leads is compared with the
/// canonical root. A link out of the root to a place that does not exist yet
/// makes the path outside, and a link to a place under the root that does not
/// exist yet does not
/// ([#1367](https://github.com/headwater-ai/headwater/issues/1367)). A loop of
/// links is outside, because it is not a path a reader can read. A path with
/// no link along it keeps the lexical answer, and so does a root that cannot
/// be made canonical.
pub fn within(root: &Path, corpus_roots: &[impl AsRef<str>], target: &str) -> Option<String> {
    let relative = typed(root, target)?;
    match escapes(root, corpus_roots, &relative) {
        true => None,
        false => Some(relative),
    }
}

/// The path, relative to `root`, of the file that `relative` reaches through
/// every symlink along it, where that file exists and is under `root`.
///
/// `None` where nothing is at the end of the path, which a dangling link and
/// a loop of links are, where the end is outside `root`, and where the root
/// cannot be made canonical. A path with no link along it gives itself back.
/// A query about a path reads this beside the lexical path, so an edit through
/// a link inside the root reaches the documents that govern the file
/// ([#1433](https://github.com/headwater-ai/headwater/issues/1433)). Neither
/// [`typed`] nor [`within`] calls it: both stay lexical, as HW-OBL-0061 states.
pub fn real_within(root: &Path, relative: &str) -> Option<String> {
    let base = root.canonicalize().ok()?;
    let real = root.join(relative).canonicalize().ok()?;
    let inside = real.strip_prefix(&base).ok()?;
    let parts: Option<Vec<&str>> = inside
        .components()
        .map(|component| component.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}

/// The first component of `relative`, joined onto `root` one at a time, that is
/// a symlink, as the path from `root` down to it. `None` when no component is
/// one, and also when a component cannot be read: the read that follows then
/// reports the failure itself. `headwater show` reads it before it reads a
/// byte, because the walk follows no link and neither does that read.
pub fn symlink_under(root: &Path, relative: &str) -> Option<String> {
    let mut at = root.to_path_buf();
    let mut walked = PathBuf::new();
    for component in Path::new(relative).components() {
        at.push(component);
        walked.push(component);
        match std::fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Some(walked.display().to_string());
            }
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    None
}

/// Whether `relative` under `root` resolves, through a symlink, to a place
/// that is neither under `root` nor, for a path under one of `corpus_roots`,
/// under where that corpus root leads. `relative` is what [`typed`] returned, so it
/// holds no `..`.
///
/// A symlink that dangles is followed to where it leads, as [`physical`]
/// follows every link, so a link out of the root to a place not written yet
/// makes the path outside, and a link to a place under the root not written
/// yet does not ([#1367](https://github.com/headwater-ai/headwater/issues/1367)).
/// A path that [`physical`] cannot resolve, a loop of links or a chain longer
/// than [`LINK_HOPS`](headwater_resolve::containment::LINK_HOPS), is outside, because it is not a path a reader can read.
fn escapes(root: &Path, corpus_roots: &[impl AsRef<str>], relative: &str) -> bool {
    let Ok(canonical_root) = root.canonicalize() else {
        return false;
    };
    let linked_corpus = corpus_roots
        .iter()
        .map(AsRef::as_ref)
        .find(|corpus_root| Path::new(relative).starts_with(corpus_root))
        .and_then(|corpus_root| root.join(corpus_root).canonicalize().ok());
    let Ok(start) = std::path::absolute(root.join(relative)) else {
        return false;
    };
    let Some(resolved) = physical(&start).map(|resolved| settled(&resolved)) else {
        return true;
    };
    let inside = resolved.starts_with(&canonical_root)
        || linked_corpus
            .as_ref()
            .is_some_and(|corpus| resolved.starts_with(corpus));
    !inside
}

/// `path` made canonical, without the verbatim `\\?\` prefix that
/// `canonicalize` puts on a drive path on Windows.
///
/// `git`, `sh` and the paths a person reads take `C:\x` and not `\\?\C:\x`:
/// git cannot spawn a hook through the verbatim spelling, and `sh` reads its
/// `?` as a pattern. The prefix is dropped only where the path without it is
/// canonical as well and names the same file, so a name that only the
/// verbatim spelling can reach, such as one that ends in a dot, keeps the
/// prefix. Everywhere else, and on every host that is not Windows, this is
/// `canonicalize` (#1601).
pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let canonical = path.canonicalize()?;
    Ok(match unverbatim(&canonical) {
        Some(plain) if plain.canonicalize().is_ok_and(|again| again == canonical) => plain,
        _ => canonical,
    })
}

/// The drive path that a verbatim `\\?\C:\x` spells, as `C:\x`, or `None`
/// for any other path, a verbatim UNC path among them. It reads the text and
/// not the host, so its cases run on every host.
fn unverbatim(path: &Path) -> Option<PathBuf> {
    let rest = path.to_str()?.strip_prefix(r"\\?\")?;
    let bytes = rest.as_bytes();
    let drive =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\';
    drive.then(|| PathBuf::from(rest))
}

/// Where a path falls in a corpus, decided by name alone — the closed set
/// [#319](https://github.com/headwater-ai/headwater/issues/319) asks for: a
/// path a caller has not written yet still lands in exactly one of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classification {
    /// Under the corpus root, and no exclusion claims it.
    Corpus,
    /// Under the corpus root, and this pattern claims it.
    Excluded(String),
    /// Not under this corpus root at all, or in [`CACHE_DIR`], which is part
    /// of no corpus root.
    Outside,
    /// Not a path this repository can classify: outside the repository root
    /// on disk, or a relative path that climbs above it.
    Unclassifiable,
}

/// One entry of the walk: a path, and what the filesystem said it was.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Relative to the repository root, with `/` separators.
    pub path: String,
    pub on_disk: PathBuf,
    pub kind: EntryKind,
    /// The exclusion that claims this path, if one does.
    pub excluded_by: Option<Exclusion>,
}

/// What the walk found, as a closed set.
#[derive(Clone, Debug)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A named pipe, a socket or a device: an entry that is not a regular
    /// file, a directory or a symlink. Nothing opens one. Opening a named pipe
    /// that has no writer blocks the process forever, so a census that read a
    /// pipe at a document path never ended (#1333).
    Special,
    /// A symlink, and where it pointed, as written. `inside` says whether a
    /// regular file or a directory of this repository is at its end, read
    /// once here with [`real_within`] so that no rule reads the disk again: a
    /// dangling link, a loop, a link that leads out of the repository and a
    /// link to a named pipe are not (#1737).
    Symlink { target: String, inside: bool },
    /// A directory the walk could not read, so the files under it are missing
    /// from the count and this entry is the only record of that. `root` marks
    /// a corpus root that is not a directory at all, which no exclusion can
    /// name and whose remedy is the declaration (#1737).
    UnreadableDirectory { error: String, root: bool },
    /// A name that is not UTF-8. It cannot be matched against a pattern that is
    /// UTF-8, so it can be neither shelved nor excluded, and the path below is
    /// the lossy form for a person to read.
    UnreadableName,
}

/// Walk each corpus root, and merge what each one yields in path order.
///
/// Missing root: one entry for that root, so that a misconfigured root is a
/// visible row rather than an empty census that reads as a clean corpus. The
/// other roots are still walked. The declaration refuses two roots that
/// overlap (#2105), and a path that two roots still yield is kept once, so no
/// file yields two entries whichever caller built the corpus.
pub fn walk(corpus: &Corpus) -> Vec<Entry> {
    let mut found = Vec::new();
    for at in &corpus.roots {
        let root = corpus.base.join(at);
        if !root.is_dir() {
            found.push(Entry {
                path: headwater_resolve::roots::shown(at).to_string(),
                on_disk: root,
                kind: EntryKind::UnreadableDirectory {
                    error: "the corpus root is not a directory".to_string(),
                    root: true,
                },
                // Never excluded: the declaration that names the root is the
                // one to correct, and an exclusion would hide the root it
                // names.
                excluded_by: None,
            });
            continue;
        }
        descend(corpus, &root, at, &mut found);
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found
}

fn descend(corpus: &Corpus, directory: &Path, prefix: &str, found: &mut Vec<Entry>) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            // `docs/locked/**` names `docs/locked` too, because `**` matches
            // zero segments, so an exclusion of what is under a directory
            // covers the directory that could not be read (#1737).
            found.push(Entry {
                // The repository root itself is `.` to a reader, never an
                // empty path.
                path: headwater_resolve::roots::shown(prefix).to_string(),
                on_disk: directory.to_path_buf(),
                kind: EntryKind::UnreadableDirectory {
                    error: error.to_string(),
                    root: false,
                },
                excluded_by: corpus.exclusion_for(prefix).cloned(),
            });
            return;
        }
    };

    for entry in entries {
        let Ok(entry) = entry else { continue };
        let on_disk = entry.path();
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            found.push(Entry {
                path: joined(
                    prefix,
                    &on_disk.file_name().unwrap_or_default().to_string_lossy(),
                ),
                on_disk,
                kind: EntryKind::UnreadableName,
                excluded_by: None,
            });
            continue;
        };
        let path = joined(prefix, name);
        let excluded_by = corpus.exclusion_for(&path).cloned();

        // `symlink_metadata` rather than `metadata`, and that single call is the
        // whole symlink rule: `metadata` follows the link, so a link to a
        // directory would read as a directory and the walk would descend
        // through it.
        let metadata = match std::fs::symlink_metadata(&on_disk) {
            Ok(metadata) => metadata,
            Err(error) => {
                found.push(Entry {
                    path,
                    on_disk,
                    kind: EntryKind::UnreadableDirectory {
                        error: error.to_string(),
                        root: false,
                    },
                    excluded_by,
                });
                continue;
            }
        };

        if metadata.is_symlink() {
            let target = std::fs::read_link(&on_disk)
                .map(|target| target.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|error| error.to_string());
            let inside = links_inside(&corpus.base, &path);
            found.push(Entry {
                path,
                on_disk,
                kind: EntryKind::Symlink { target, inside },
                excluded_by,
            });
        } else if metadata.is_dir() {
            // The one directory the walk does not enter. A walk that starts at
            // it or below it never meets it here.
            if path != CACHE_DIR {
                descend(corpus, &on_disk, &path, found);
            }
        } else {
            found.push(Entry {
                path,
                on_disk,
                kind: match metadata.is_file() {
                    true => EntryKind::File,
                    false => EntryKind::Special,
                },
                excluded_by,
            });
        }
    }
}

/// `name` under the directory `prefix`, relative to the repository root. The
/// repository root is the empty prefix, and a name under it is the name alone:
/// `decisions`, never `/decisions` and never `./decisions` (#2528).
fn joined(prefix: &str, name: &str) -> String {
    match prefix {
        "" => name.to_string(),
        _ => format!("{prefix}/{name}"),
    }
}

/// Whether the link at `path` leads to a regular file or a directory of the
/// repository at `base`. [`real_within`] already answers `None` for a dangling
/// link, a loop and a link out of the repository, and a named pipe, a socket
/// or a device at the end is not a file the census could read either.
fn links_inside(base: &Path, path: &str) -> bool {
    real_within(base, path).is_some_and(|real| {
        std::fs::metadata(base.join(real))
            .map(|end| end.is_file() || end.is_dir())
            .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch path that is removed when this value is dropped, so a test that
    /// panics leaves no tree in the temporary directory (#2164).
    struct Scratch(std::path::PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = std::path::Path;
        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl AsRef<std::path::Path> for Scratch {
        fn as_ref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The base of a scratch tree that binds a socket. A socket path holds at
    /// most 103 bytes on macOS and 107 on Linux, and a runner's `TMPDIR` can be
    /// longer than that by itself. So the base is `TMPDIR` when `room` more
    /// bytes still fit under it, and `/tmp` only when they do not (#2164).
    #[cfg(unix)]
    fn socket_base(room: usize) -> std::path::PathBuf {
        let tmp = std::env::temp_dir();
        if tmp.as_os_str().len() + room <= 103 {
            tmp
        } else {
            std::path::PathBuf::from("/tmp")
        }
    }

    /// #1601: the text of a verbatim drive path loses its `\\?\` prefix, and
    /// the text of no other path changes.
    #[test]
    fn unverbatim_reads_a_verbatim_drive_path_and_no_other_path() {
        assert_eq!(
            unverbatim(Path::new(r"\\?\C:\x\y")),
            Some(PathBuf::from(r"C:\x\y"))
        );
        assert_eq!(
            unverbatim(Path::new(r"\\?\d:\")),
            Some(PathBuf::from(r"d:\"))
        );
        for other in [
            r"\\?\UNC\host\share\x",
            r"\\?\C:",
            r"\\?\1:\x",
            r"\\?\Volume{0}\x",
            r"\\.\C:\x",
            r"C:\x",
            "/tmp/x",
        ] {
            assert_eq!(unverbatim(Path::new(other)), None, "{other}");
        }
    }

    /// #1601: `canonical` names the file `canonicalize` names, with no
    /// verbatim prefix. Where a canonical path carries no prefix, as on every
    /// host that is not Windows, the two are equal.
    #[test]
    fn canonical_names_the_file_canonicalize_names_with_no_verbatim_prefix() {
        let at = Scratch(
            std::env::temp_dir().join(format!("headwater-census-canonical-{}", std::process::id())),
        );
        std::fs::create_dir_all(at.join("sub")).expect("the scratch tree is made");
        let spelled = at.join("sub").join("..").join("sub");
        let plain = canonical(&spelled).expect("the path is canonical");
        let full = spelled.canonicalize().expect("canonicalize reads it");
        assert!(!plain.to_string_lossy().starts_with(r"\\?\"), "{plain:?}");
        assert_eq!(plain.canonicalize().expect("it reads again"), full);
        if !full.to_string_lossy().starts_with(r"\\?\") {
            assert_eq!(plain, full);
        }
        assert!(canonical(&at.join("missing")).is_err());
    }

    /// #1601: on Windows a directory whose name ends in a dot can be reached
    /// only by the verbatim spelling, because the plain one drops the dot.
    /// So `canonical` keeps the `\\?\` prefix on it, and gives no path that
    /// names a different file.
    #[cfg(windows)]
    #[test]
    fn canonical_keeps_the_verbatim_prefix_where_the_plain_spelling_names_another_file() {
        let at = Scratch(
            std::env::temp_dir().join(format!("headwater-census-dot-{}", std::process::id())),
        );
        std::fs::create_dir_all(&at.0).expect("the scratch directory is made");
        let verbatim = at.canonicalize().expect("it is canonical").join("dot.");
        std::fs::create_dir(&verbatim).expect("the verbatim spelling makes `dot.`");
        let answer = canonical(&verbatim);
        let _ = std::fs::remove_dir(&verbatim);
        let answer = answer.expect("`dot.` is canonical");
        assert!(answer.to_string_lossy().starts_with(r"\\?\"), "{answer:?}");
        assert!(answer.to_string_lossy().ends_with("dot."), "{answer:?}");
    }

    /// #1601: on Windows a root spelled as `std::env::temp_dir()` spells it,
    /// which can be a short name such as `RUNNER~1` and has no `\\?\` prefix,
    /// reads a path under it as inside, and so do the canonical spelling and
    /// the verbatim one. Before the fix every spelling but the verbatim one
    /// was outside, so `headwater explain src/lib.rs` refused a file it could
    /// read.
    #[cfg(windows)]
    #[test]
    fn within_reads_a_path_under_a_root_in_each_windows_spelling() {
        let root = Scratch(
            std::env::temp_dir().join(format!("headwater-census-spelling-{}", std::process::id())),
        );
        std::fs::create_dir_all(root.join("docs")).expect("the root is made");
        std::fs::write(root.join("docs/x.md"), b"x\n").expect("it writes");
        let verbatim = root.canonicalize().expect("the root is canonical");
        let plain = canonical(&root).expect("the root is canonical");
        for spelling in [root.0.clone(), plain, verbatim] {
            for target in ["docs/x.md", "docs/new.md", "./docs/x.md"] {
                assert_eq!(
                    within(&spelling, &["docs"], target).as_deref(),
                    Some(target.trim_start_matches("./")),
                    "{target} under {spelling:?}"
                );
            }
        }
    }

    /// `socket_base` takes `TMPDIR` where the socket still fits under it, and
    /// `/tmp` where it does not (#2164).
    #[cfg(unix)]
    #[test]
    fn socket_base_takes_tmpdir_where_the_socket_fits_and_tmp_where_it_does_not() {
        // `TMPDIR` as `std::env::temp_dir` reads it on Unix. Unset, both answers
        // are `/tmp`, so run this with `TMPDIR` set to tell them apart.
        let set = std::env::var_os("TMPDIR").filter(|tmp| !tmp.is_empty() && tmp.len() <= 103);
        if let Some(tmp) = set {
            assert_eq!(socket_base(0), std::path::Path::new(&tmp));
        }
        assert_eq!(socket_base(104), std::path::Path::new("/tmp"));
    }

    fn fixture_corpus() -> Corpus {
        Corpus::new(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
            "walk",
        )
    }

    /// #2528: the repository root is a corpus root, in every spelling of it.
    /// The walk of the fixture tree as a repository of its own writes each
    /// path that the walk of `walk` under its parent writes, less the `walk/`
    /// in front: no path opens `/` and none opens `./`.
    #[test]
    fn the_walk_of_the_repository_root_writes_paths_with_nothing_in_front() {
        let under_parent: Vec<String> = walk(&fixture_corpus())
            .into_iter()
            .map(|entry| {
                entry
                    .path
                    .strip_prefix("walk/")
                    .expect("every path is under `walk/`")
                    .to_string()
            })
            .collect();
        assert!(under_parent.len() > 10, "the fixture tree is thin");
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/walk");
        for spelling in ["", ".", "./", "./."] {
            let corpus = Corpus::new(&base, spelling);
            assert_eq!(corpus.roots, [String::new()], "`{spelling}`");
            let paths: Vec<String> = walk(&corpus).into_iter().map(|entry| entry.path).collect();
            assert_eq!(paths, under_parent, "`{spelling}`");
        }
        // Another root in three spellings is one root too.
        for spelling in ["walk/", "./walk", "walk/."] {
            let corpus = Corpus::new(base.parent().expect("it has a parent"), spelling);
            assert_eq!(corpus.roots, ["walk".to_string()], "`{spelling}`");
        }
    }

    /// #2528: under the repository root every repository path is in the
    /// corpus unless an exclusion claims it, and a path that climbs out is
    /// still no path of the repository.
    #[test]
    fn classify_reads_the_repository_root_as_holding_every_path() {
        // Two directories that are absolute on every platform. `/repository`
        // has no drive letter, so on Windows it is a relative path, and the
        // case read it as one (CI, 2026-12-23).
        let base = std::env::temp_dir().join("headwater-census-a-repository");
        let elsewhere = std::env::temp_dir().join("headwater-census-elsewhere");
        assert!(base.is_absolute() && elsewhere.is_absolute());
        for spelling in ["", ".", "./"] {
            let corpus = Corpus::new(&base, spelling).excluding(vec![Exclusion::new(
                "vendor/**",
                "a declared exclusion, so that a test has one",
            )]);
            for path in ["README.md", "decisions/0001-x.md", "./decisions/0001-x.md"] {
                assert_eq!(
                    corpus.classify(Path::new(path)),
                    Classification::Corpus,
                    "`{spelling}`: `{path}`"
                );
            }
            assert_eq!(
                corpus.classify(&base.join("decisions").join("0001-x.md")),
                Classification::Corpus,
                "`{spelling}`"
            );
            assert_eq!(
                corpus.classify(Path::new("vendor/a/b.md")),
                Classification::Excluded("vendor/**".to_string()),
                "`{spelling}`"
            );
            assert_eq!(
                corpus.classify(Path::new("../outside.md")),
                Classification::Unclassifiable,
                "`{spelling}`"
            );
            assert_eq!(
                corpus.classify(&elsewhere.join("a.md")),
                Classification::Unclassifiable,
                "`{spelling}`"
            );
        }
    }

    /// The paths the walk gives under `root`, over a tree that holds a cache
    /// folder and each path that looks like one and is not.
    fn walked_beside_a_cache(label: &str, root: &str) -> (Vec<String>, Corpus, Scratch) {
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-census-cache-{label}-{}",
            std::process::id()
        )));
        for path in [
            ".headwater/cache/.gitignore",
            ".headwater/cache/checks",
            ".headwater/cache/deep/a.md",
            ".headwater/cache-notes/a.md",
            ".headwater/taxonomy.yml",
            "cache/a.md",
            "sub/.headwater/cache/a.md",
        ] {
            let to = at.join(path);
            std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("it is made");
            std::fs::write(to, "x").expect("it writes");
        }
        let corpus = Corpus::new(&*at, root);
        let paths = walk(&corpus).into_iter().map(|entry| entry.path).collect();
        (paths, corpus, at)
    }

    /// #2916: the cache folder of the repository is part of no corpus root,
    /// for the walk and for `classify` alike. Every other path keeps its row:
    /// a longer name, the same name below another folder, and what the team
    /// keeps beside the cache.
    #[test]
    fn the_cache_folder_of_the_repository_is_part_of_no_corpus_root() {
        let kept = [
            ".headwater/cache-notes/a.md",
            ".headwater/taxonomy.yml",
            "cache/a.md",
            "sub/.headwater/cache/a.md",
        ];
        let (paths, corpus, _at) = walked_beside_a_cache("repository", ".");
        assert_eq!(paths, kept);
        for path in kept {
            assert_eq!(
                corpus.classify(Path::new(path)),
                Classification::Corpus,
                "`{path}`"
            );
        }
        // An exclusion that names the folder does not claim it back.
        let excluding = corpus
            .clone()
            .excluding(vec![Exclusion::new(".headwater/**", "a reason")]);
        for path in [
            ".headwater/cache",
            ".headwater/cache/checks",
            ".headwater/cache/not/there.md",
        ] {
            for corpus in [&corpus, &excluding] {
                assert_eq!(
                    corpus.classify(Path::new(path)),
                    Classification::Outside,
                    "`{path}`"
                );
            }
        }

        let (paths, _, _at) = walked_beside_a_cache("headwater", ".headwater");
        assert_eq!(paths, kept[..2]);
    }

    /// #2916: a walk that starts at the cache folder, or below it, reads it. A
    /// pattern that names the folder starts such a walk.
    #[test]
    fn a_root_at_the_cache_folder_or_below_it_is_walked() {
        for (label, root, expected) in [
            (
                "at",
                ".headwater/cache",
                &[
                    ".headwater/cache/.gitignore",
                    ".headwater/cache/checks",
                    ".headwater/cache/deep/a.md",
                ][..],
            ),
            (
                "below",
                ".headwater/cache/deep",
                &[".headwater/cache/deep/a.md"][..],
            ),
        ] {
            let (paths, corpus, _at) = walked_beside_a_cache(label, root);
            assert_eq!(paths, expected, "`{root}`");
            for path in expected {
                assert_eq!(
                    corpus.classify(Path::new(path)),
                    Classification::Corpus,
                    "`{root}`: `{path}`"
                );
            }
        }
    }

    /// #2916: the engine makes a folder. A file or a link at that path is
    /// something a person put there, so it keeps its row.
    #[test]
    fn a_file_or_a_link_at_the_path_of_the_cache_keeps_its_row() {
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-census-cache-no-folder-{}",
            std::process::id()
        )));
        std::fs::create_dir_all(at.join(".headwater")).expect("it is made");
        std::fs::create_dir_all(at.join("elsewhere")).expect("it is made");
        std::fs::write(at.join(".headwater/cache"), "x").expect("it writes");
        let entries = walk(&Corpus::new(&*at, "."));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, ".headwater/cache");
        assert!(matches!(entries[0].kind, EntryKind::File));

        #[cfg(unix)]
        {
            std::fs::remove_file(at.join(".headwater/cache")).expect("it goes");
            std::os::unix::fs::symlink("../elsewhere", at.join(".headwater/cache"))
                .expect("the link is made");
            let entries = walk(&Corpus::new(&*at, "."));
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].path, ".headwater/cache");
            assert!(matches!(entries[0].kind, EntryKind::Symlink { .. }));
        }
    }

    /// A root that is missing is one row, and the row for the repository
    /// root names it `.`, never an empty path.
    #[test]
    fn a_missing_repository_root_is_a_row_named_dot() {
        let nowhere = std::env::temp_dir().join(format!(
            "headwater-census-no-repository-{}",
            std::process::id()
        ));
        let entries = walk(&Corpus::new(&nowhere, "./"));
        let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(paths, ["."]);
    }

    /// A name that is not UTF-8 is a row too, and under the repository root
    /// its lossy path has nothing in front, as every other row has.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf8_under_the_repository_root_has_nothing_in_front() {
        use std::os::unix::ffi::OsStrExt;
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-census-lossy-repository-{}",
            std::process::id()
        )));
        std::fs::create_dir_all(&*at).expect("the directory is made");
        let name = std::ffi::OsStr::from_bytes(b"bad\xff.md");
        if std::fs::write(at.join(name), "x").is_err() {
            // A file system that takes only UTF-8 names cannot hold the case.
            return;
        }
        let entries = walk(&Corpus::new(&*at, "."));
        assert_eq!(entries.len(), 1);
        assert!(matches!(entries[0].kind, EntryKind::UnreadableName));
        assert_eq!(entries[0].path, "bad\u{fffd}.md");
    }

    /// A repository root that is a directory and does not read is one row
    /// too, and it is named `.` as the missing one is.
    #[cfg(unix)]
    #[test]
    fn a_repository_root_that_does_not_read_is_a_row_named_dot() {
        use std::os::unix::fs::PermissionsExt;
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-census-locked-repository-{}",
            std::process::id()
        )));
        std::fs::create_dir_all(&*at).expect("the directory is made");
        std::fs::set_permissions(&*at, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        let readable = std::fs::read_dir(&*at).is_ok();
        let entries = walk(&Corpus::new(&*at, "."));
        std::fs::set_permissions(&*at, std::fs::Permissions::from_mode(0o755))
            .expect("the mode is set back");
        if readable {
            // A process that no mode stops, such as root, reads the
            // directory, so there is no row to name.
            return;
        }
        let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(paths, ["."]);
    }

    #[test]
    fn the_walk_is_ordered_by_path_so_two_runs_report_alike() {
        let entries = walk(&fixture_corpus());
        let paths: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        let mut sorted = paths.clone();
        sorted.sort_unstable();
        assert_eq!(paths, sorted);
        assert!(
            entries.len() > 10,
            "the fixture tree is thin: {}",
            entries.len()
        );
    }

    /// Two roots give the entries of both, merged in path order, and a missing
    /// root gives its own row beside them. Two roots that overlap still give
    /// each file one entry, whichever caller built the corpus (#2105).
    #[test]
    fn each_root_is_walked_once_and_merged_in_path_order() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let one = walk(&fixture_corpus());
        let both = walk(&Corpus::rooted(&base, &["walk", "missing-root"]));
        assert_eq!(both.len(), one.len() + 1, "one row for the missing root");
        assert!(both.iter().any(|entry| entry.path == "missing-root"
            && matches!(entry.kind, EntryKind::UnreadableDirectory { .. })));
        let paths: Vec<&str> = both.iter().map(|e| e.path.as_str()).collect();
        let mut sorted = paths.clone();
        sorted.sort_unstable();
        assert_eq!(paths, sorted);
        let overlapping = walk(&Corpus::rooted(&base, &["walk", "walk"]));
        assert_eq!(overlapping.len(), one.len(), "no file yields two entries");
    }

    #[test]
    fn a_symlink_is_an_entry_and_is_never_followed() {
        let entries = walk(&fixture_corpus());
        let links: Vec<&Entry> = entries
            .iter()
            .filter(|e| matches!(e.kind, EntryKind::Symlink { .. }))
            .collect();
        assert!(!links.is_empty(), "the fixture tree has no symlink in it");
        // The proof that nothing followed the link to a directory: no entry
        // sits under it. Following it would have duplicated the whole subtree
        // into the denominator.
        assert!(
            !entries
                .iter()
                .any(|e| e.path.contains("link-to-directory/")),
            "the walk descended through a symlink"
        );
    }

    /// The walk says of each link whether a regular file or a directory of
    /// the repository is at its end, which is the one link
    /// `census.entry.unread` spares (#1737). The base of the fixture corpus
    /// is `fixtures/`, so the link to the repository's README leads out.
    #[test]
    fn a_symlink_says_whether_it_leads_to_a_file_or_directory_inside() {
        let entries = walk(&fixture_corpus());
        let inside = |path: &str| match entries.iter().find(|e| e.path == path) {
            Some(Entry {
                kind: EntryKind::Symlink { inside, .. },
                ..
            }) => *inside,
            other => panic!("{path} is not a link: {other:?}"),
        };
        assert!(inside("walk/link-to-file.md"));
        assert!(inside("walk/link-to-directory"));
        assert!(!inside("walk/broken-link.md"));
        assert!(!inside("walk/link-outside.md"));
    }

    /// A directory the walk could not read carries the exclusion that names
    /// what is under it, because `**` matches zero segments (#1737). The case
    /// cannot run as root, which reads every directory.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_directory_carries_the_exclusion_of_what_is_under_it() {
        use std::os::unix::fs::PermissionsExt;
        let base = Scratch(std::env::temp_dir().join(format!(
            "hw-walk-locked-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("a clock later than the epoch")
                .subsec_nanos()
        )));
        let locked = base.join("docs/locked");
        std::fs::create_dir_all(&locked).expect("the directory is made");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
            .expect("the directory is locked");
        let readable = std::fs::read_dir(&locked).is_ok();
        let entries =
            walk(
                &Corpus::new(base.to_path_buf(), "docs").excluding(vec![Exclusion::new(
                    "docs/locked/**",
                    "nothing under it is corpus content",
                )]),
            );
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755))
            .expect("the directory is unlocked");
        if readable {
            eprintln!("skipped: this process reads a directory with no read permission");
            return;
        }
        let entry = entries
            .iter()
            .find(|e| e.path == "docs/locked")
            .expect("the directory is an entry");
        assert!(matches!(
            entry.kind,
            EntryKind::UnreadableDirectory { root: false, .. }
        ));
        assert!(entry.excluded_by.is_some(), "{entry:?}");
    }

    /// A named pipe and a socket are each an entry of their own kind and not
    /// a file, so no reader of the walk opens one by mistake (#1333). Opening
    /// a named pipe that has no writer blocks forever. A socket path must fit
    /// in 108 bytes, and a temporary directory on a CI runner can be longer
    /// than that, so the root is under `socket_base`.
    #[cfg(unix)]
    #[test]
    fn a_named_pipe_and_a_socket_are_special_entries_and_not_files() {
        let name = format!(
            "hw-walk-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("a clock later than the epoch")
                .subsec_nanos()
        );
        let at = Scratch(socket_base(1 + name.len() + "/docs/s.md".len()).join(name));
        std::fs::create_dir_all(at.join("docs")).expect("the root is made");
        std::fs::write(at.join("docs/a.md"), "# A\n").expect("the file writes");
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("docs/x.md"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
        let socket = std::os::unix::net::UnixListener::bind(at.join("docs/s.md"))
            .expect("the socket is bound");

        let entries = walk(&Corpus::new(at.to_path_buf(), "docs"));
        drop(socket);
        std::fs::remove_dir_all(&at).ok();
        let kind = |path: &str| {
            entries
                .iter()
                .find(|entry| entry.path == path)
                .map(|entry| entry.kind.clone())
        };
        assert!(matches!(kind("docs/x.md"), Some(EntryKind::Special)));
        assert!(matches!(kind("docs/s.md"), Some(EntryKind::Special)));
        assert!(matches!(kind("docs/a.md"), Some(EntryKind::File)));
    }

    #[test]
    fn a_missing_root_is_a_row_rather_than_an_empty_census() {
        let entries = walk(&Corpus::new(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
            "no-such-directory",
        ));
        assert_eq!(entries.len(), 1);
        assert!(matches!(
            entries[0].kind,
            EntryKind::UnreadableDirectory { root: true, .. }
        ));
        // An exclusion never names a missing root: the declaration that
        // names the root is the one to correct (#1737).
        let excluded = walk(
            &Corpus::new(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"),
                "no-such-directory",
            )
            .excluding(vec![Exclusion::new("no-such-directory/**", "a test")]),
        );
        assert!(excluded[0].excluded_by.is_none());
    }

    #[test]
    fn an_excluded_file_is_still_walked_and_carries_the_rule_that_excluded_it() {
        let corpus = fixture_corpus().excluding(vec![Exclusion::new(
            "walk/excluded/**",
            "a declared exclusion, so that a test has one",
        )]);
        let entries = walk(&corpus);
        let excluded: Vec<&Entry> = entries.iter().filter(|e| e.excluded_by.is_some()).collect();
        assert!(!excluded.is_empty(), "nothing under walk/excluded/");
        // The rule of distribution and federation (docs/spec/distribution-and-federation.md) applied to the walk: the exclusion changes the
        // outcome of a row and never the presence of one.
        assert!(entries.iter().any(|e| e.path.starts_with("walk/excluded/")));
    }

    /// [#319](https://github.com/headwater-ai/headwater/issues/319): the four
    /// states a path falls into, none of which needs the path to exist. This
    /// is the test the issue's first Done-when bar asks for.
    #[test]
    fn classify_answers_for_a_path_with_no_file_behind_it() {
        let corpus = fixture_corpus().excluding(vec![Exclusion::new(
            "walk/excluded/**",
            "a declared exclusion, so that a test has one",
        )]);

        assert_eq!(
            corpus.classify(Path::new("walk/never-written.md")),
            Classification::Corpus
        );
        assert_eq!(
            corpus.classify(Path::new("walk/excluded/never-written.md")),
            Classification::Excluded("walk/excluded/**".to_string())
        );
        assert_eq!(
            corpus.classify(Path::new("engine/never-written.rs")),
            Classification::Outside
        );
        assert_eq!(
            corpus.classify(Path::new("/etc/passwd")),
            Classification::Unclassifiable
        );
        assert_eq!(
            corpus.classify(Path::new("../../etc/passwd")),
            Classification::Unclassifiable
        );

        // The absolute form of the same path on disk answers exactly as the
        // relative form does — a caller with either shape gets one verdict.
        let absolute = corpus.base.join("walk/never-written.md");
        assert_eq!(corpus.classify(&absolute), Classification::Corpus);
    }

    /// #1249: `within` is `typed`, less every path that passes through a
    /// symlink out of the root, other than the corpus root the walk follows. A
    /// link that stays inside, a path with nothing on disk, a path under a
    /// linked corpus root and the root itself keep the lexical answer. `typed` still
    /// reads the escaping path lexically, because a lookup of a census row
    /// reads that and not this.
    #[cfg(unix)]
    #[test]
    fn within_refuses_a_path_through_a_symlink_that_leads_out_of_the_root() {
        let base = Scratch(
            std::env::temp_dir().join(format!("headwater-census-within-{}", std::process::id())),
        );
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir_all(root.join("docs")).expect("the root is made");
        std::fs::create_dir_all(&elsewhere).expect("the outside is made");
        std::fs::write(elsewhere.join("x.md"), b"outside\n").expect("it writes");
        std::os::unix::fs::symlink(&elsewhere, root.join("escape")).expect("a link out");
        std::os::unix::fs::symlink(root.join("docs"), root.join("inside")).expect("a link in");
        // A corpus root that is itself a link out, as a scratch root shares a
        // corpus with a real tree: the walk follows it, so a path under it is
        // inside, and a link below it that leads out again is not.
        std::fs::create_dir_all(elsewhere.join("corpus/shelf")).expect("the linked corpus");
        std::os::unix::fs::symlink(elsewhere.join("corpus"), root.join("linked"))
            .expect("a linked corpus root");
        std::os::unix::fs::symlink(&elsewhere, elsewhere.join("corpus/out"))
            .expect("a link out below the corpus root");
        // The linked root may be the second of two roots, and the walk follows
        // it all the same; a list that does not name it leaves the path out
        // (#2105).
        assert_eq!(
            within(&root, &["docs", "linked"], "linked/shelf/new.md").as_deref(),
            Some("linked/shelf/new.md")
        );
        assert_eq!(within(&root, &["docs"], "linked/shelf/new.md"), None);
        // #1367: a link that dangles still leads somewhere. One that leads out
        // of the root makes the path outside, although nothing is at its
        // target, and one that leads to a place under the root that is not
        // written yet keeps the path inside. A loop of links leads nowhere a
        // reader can read, so it is outside too.
        std::os::unix::fs::symlink(base.join("nowhere/dir"), root.join("docs/dang"))
            .expect("a dangling link out");
        std::os::unix::fs::symlink(root.join("docs/missing-dir"), root.join("docs/stub"))
            .expect("a dangling link in");
        std::os::unix::fs::symlink("missing-dir", root.join("docs/near"))
            .expect("a relative dangling link in");
        std::os::unix::fs::symlink("dang/deeper", root.join("docs/chain"))
            .expect("a dangling link through a dangling link out");
        std::os::unix::fs::symlink("loop", root.join("docs/loop")).expect("a link loop");
        std::os::unix::fs::symlink("../../nowhere/dir", root.join("docs/up"))
            .expect("a relative dangling link that climbs out");
        std::os::unix::fs::symlink("missing/../dang", root.join("docs/hop"))
            .expect("a link through a missing part back to a dangling link out");

        let cases: [(&str, Option<&str>); 23] = [
            ("linked/shelf/new.md", Some("linked/shelf/new.md")),
            ("./linked/new.md", Some("linked/new.md")),
            ("linked/out/x.md", None),
            ("escape/corpus/shelf/new.md", None),
            ("escape/x.md", None),
            ("./escape/x.md", None),
            ("escape/never-written.md", None),
            ("escape", None),
            ("inside/x.md", Some("inside/x.md")),
            ("docs/never-written.md", Some("docs/never-written.md")),
            ("./", Some("")),
            ("../elsewhere/x.md", None),
            ("docs/dang/new.md", None),
            ("docs/dang", None),
            ("./docs/dang/new.md", None),
            ("docs/chain/new.md", None),
            ("docs/loop/new.md", None),
            ("docs/up/new.md", None),
            ("docs/hop/new.md", None),
            ("docs/stub/new.md", Some("docs/stub/new.md")),
            ("docs/stub", Some("docs/stub")),
            ("docs/near/new.md", Some("docs/near/new.md")),
            ("docs/near/dang/new.md", Some("docs/near/dang/new.md")),
        ];
        let answers: Vec<(&str, Option<String>)> = cases
            .iter()
            .map(|(target, _)| (*target, within(&root, &["linked"], target)))
            .collect();
        // The same root reached through a symlink, as `/tmp` is on macOS or a
        // linked home directory is: `--root` is never made canonical before
        // it arrives, so every comparison has to be, and each case answers
        // what it answers over the root itself.
        let via = base.join("via");
        std::os::unix::fs::symlink(&root, &via).expect("a root reached by a link");
        let answers_via: Vec<Option<String>> = cases
            .iter()
            .map(|(target, _)| within(&via, &["linked"], target))
            .collect();
        // #1334: each case again as an absolute path typed through the link,
        // against the root reached the other way, as a shell in a macOS
        // temporary directory types it. Most of these name no file, so the
        // root has to be found among the leading parts of the path that exist.
        let absolute: Vec<(String, Option<String>)> = cases
            .iter()
            .map(|(target, _)| {
                let typed_through = via.join(target).display().to_string();
                let answer = within(&root, &["linked"], &typed_through);
                (typed_through, answer)
            })
            .collect();
        // And each case typed through the root itself, against the root
        // reached by the link. Under the linked corpus root, only the leading
        // part that is the root reads the path lexically below it, as
        // `linked` is the one link the walk follows.
        let physical: Vec<(String, Option<String>)> = cases
            .iter()
            .map(|(target, _)| {
                let typed_through = root.join(target).display().to_string();
                let answer = within(&via, &["linked"], &typed_through);
                (typed_through, answer)
            })
            .collect();
        let back_to_corpus = within(
            &root,
            &["linked"],
            &root
                .join("..")
                .join(root.file_name().expect("the root has a name"))
                .join("linked/shelf/new.md")
                .display()
                .to_string(),
        );
        let missing = typed(
            &root,
            &via.join("docs/never-written.md").display().to_string(),
        );
        // A link below the root back to the root is read as its name, as the
        // lexical read names it, so the shortest leading part that is the
        // root stands for it and not the longest.
        std::os::unix::fs::symlink(&root, root.join("again")).expect("a link back to the root");
        let again = typed(
            &root,
            &via.join("again/never-written.md").display().to_string(),
        );
        // A path that climbs out of the root with `..` and comes back in
        // names the root at more than one leading part, and the shortest one
        // leaves the rest of the path climbing above it. The first leading
        // part, from the shortest up, that the rest stays under is the root.
        // A link outside the root that leads into a directory under it names
        // no leading part that is the root, so the longest leading part that
        // exists is made canonical and the rest is joined back on, with a
        // file at the target or without one.
        let links = base.join("links");
        std::fs::create_dir_all(&links).expect("the links directory");
        std::os::unix::fs::symlink(root.join("docs"), links.join("into")).expect("a link in");
        std::fs::write(root.join("docs/present.md"), b"present\n").expect("it writes");
        let into: Vec<(String, Option<String>, &str)> = [
            ("into/never-written.md", "docs/never-written.md"),
            ("into/present.md", "docs/present.md"),
            ("into/new/../never-written.md", "docs/never-written.md"),
            ("into/stub/new.md", "docs/stub/new.md"),
        ]
        .iter()
        .flat_map(|(target, expected)| {
            let target = links.join(target).display().to_string();
            // The root as given, the root reached by a link, and the root
            // spelled with a `..` in it, as `--root ..` is once it is made
            // absolute: only the canonical root is the same for all three,
            // so the third read compares with it.
            [root.clone(), via.clone(), root.join("docs/..")]
                .into_iter()
                .flat_map(move |at| {
                    let target = target.clone();
                    let typed_answer = typed(&at, &target);
                    let within_answer = within(&at, &["linked"], &target);
                    [
                        (
                            format!("typed {target} under {}", at.display()),
                            typed_answer,
                            *expected,
                        ),
                        (
                            format!("within {target} under {}", at.display()),
                            within_answer,
                            *expected,
                        ),
                    ]
                })
                .collect::<Vec<_>>()
        })
        .collect();
        // #1367: a link outside the root into it, and then a dangling link
        // under the root that leads out again. `typed` stays lexical and
        // names the path under the root; `within` follows the dangling link
        // and refuses it.
        let into_dangling: Vec<(String, Option<String>, Option<String>)> =
            [root.clone(), via.clone(), root.join("docs/..")]
                .into_iter()
                .map(|at| {
                    let target = links.join("into/dang/new.md").display().to_string();
                    let typed_answer = typed(&at, &target);
                    let within_answer = within(&at, &["linked"], &target);
                    (
                        format!("{target} under {}", at.display()),
                        typed_answer,
                        within_answer,
                    )
                })
                .collect();
        let name = root.file_name().expect("the root has a name");
        let back_in: Vec<(String, Option<String>)> = [
            root.join("..").join(name).join("docs/never-written.md"),
            root.join("docs/../..")
                .join(name)
                .join("docs/never-written.md"),
            via.join("../via/docs/never-written.md"),
            via.join("..").join(name).join("docs/never-written.md"),
        ]
        .iter()
        .map(|target| {
            let target = target.display().to_string();
            let answer = typed(&root, &target);
            (target, answer)
        })
        .collect();
        let lexical = typed(&root, "escape/x.md");
        let _ = std::fs::remove_dir_all(&base);
        for ((target, expected), (_, answer)) in cases.iter().zip(&answers) {
            assert_eq!(answer.as_deref(), *expected, "`within` on `{target}`");
        }
        for ((target, expected), answer) in cases.iter().zip(&answers_via) {
            assert_eq!(
                answer.as_deref(),
                *expected,
                "`within` on `{target}` under a root reached by a link"
            );
        }
        for ((_, expected), (target, answer)) in cases.iter().zip(&absolute) {
            assert_eq!(
                answer.as_deref(),
                *expected,
                "`within` on the absolute `{target}` typed through a link to the root"
            );
        }
        assert_eq!(
            missing.as_deref(),
            Some("docs/never-written.md"),
            "`typed` finds the root under an absolute path with no file"
        );
        assert_eq!(
            again.as_deref(),
            Some("again/never-written.md"),
            "`typed` reads a link back to the root by its name"
        );
        for ((_, expected), (target, answer)) in cases.iter().zip(&physical) {
            assert_eq!(
                answer.as_deref(),
                *expected,
                "`within` on the absolute `{target}` against a root reached by a link"
            );
        }
        assert_eq!(
            back_to_corpus.as_deref(),
            Some("linked/shelf/new.md"),
            "`within` on a path that leaves the root and comes back under the linked corpus root"
        );
        for (target, answer, expected) in &into {
            assert_eq!(
                answer.as_deref(),
                Some(*expected),
                "`typed` on `{target}`, through a link outside the root into it"
            );
        }
        for (target, typed_answer, within_answer) in &into_dangling {
            assert_eq!(
                typed_answer.as_deref(),
                Some("docs/dang/new.md"),
                "`typed` on `{target}` stays lexical"
            );
            assert_eq!(
                within_answer.as_deref(),
                None,
                "`within` on `{target}`, through a link into the root and a dangling link out of it"
            );
        }
        for (target, answer) in &back_in {
            assert_eq!(
                answer.as_deref(),
                Some("docs/never-written.md"),
                "`typed` on `{target}`, which leaves the root and comes back"
            );
        }
        assert_eq!(
            lexical.as_deref(),
            Some("escape/x.md"),
            "`typed` stays lexical"
        );
    }
}
