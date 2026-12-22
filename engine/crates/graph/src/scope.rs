// SPDX-License-Identifier: Apache-2.0
//! The governed scope: the part of the tree a corpus expects a `governance`
//! edge to reach (#951).
//!
//! A scope is declared on an anchor kind, as `anchors.<kind>.scope`, a list of
//! patterns in the language of
//! [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md).
//! It is a claim by the corpus about itself, and a corpus that declares none
//! expects nothing.
//!
//! This module is the one reader of that declaration. It answers three
//! questions, and each caller asks the one it needs:
//!
//! - [`Scope::contains`]: is one path inside the scope. A pure pattern test,
//!   with no walk, so a hook can ask it of one changed path.
//! - [`Scope::unmatched`]: which pattern matches no entry of the tree.
//!   `taxonomy validate` refuses each one.
//! - [`Scope::reach`]: which entries each pattern admits. `taxonomy audit`
//!   reads this and the graph's edges.
//!
//! The last two go through the anchor kind's own resolver, so "matches an
//! entry" means for a scope exactly what it means for an anchor: the same
//! prefix walk, the same corpus exclusions, the same reading of a pattern that
//! opens with `**/` over the files git tracks, and the same refusal of every
//! other pattern that opens on a wildcard. No second matcher exists here.
//!
//! Two readings sit beside the resolver's, both ruled by the owner on
//! 2026-09-25. A scope counts only files git does not ignore, so a cache that
//! one host wrote and CI never sees moves no figure: [`Ignored`] carries the
//! list and [`Scope::ignoring`] applies it. A taxonomy with no tree beside it,
//! which is what a taxonomy published as its own repository is, has nothing to
//! count: [`Scope::tree_is_absent`] says so, and `taxonomy validate` prints a
//! notice rather than refusing each pattern. A directory the root's own
//! package manifest names under `contents` is the taxonomy's, not a tree
//! (#1103), which [`tree_directories`] applies.

use crate::anchors::{normalize, Binding, Resolvers};
use crate::declarations::Declarations;
use headwater_meta::pattern::Pattern;
use std::path::Path;

/// The paths git's ignore rules exclude under a tree, relative to its root.
///
/// [`headwater_vcs::ignored`] is the reader, so git decides what it ignores
/// and this crate matches no ignore pattern itself. A whole ignored directory
/// arrives as one entry ending in `/`. Empty where the tree is not in a git
/// repository, because no ignore rule binds a tree git does not see.
///
/// Only a verb that is not the check, the gate or the probe reads this: [the check layer](../../../../docs/spec/check-layer.md)
/// keeps every version control command off that loop, so `Graph::build`
/// counts the scope with nothing ignored and `taxonomy audit` drops the
/// ignored entries afterward with [`Reach::retain_unignored`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ignored {
    entries: Vec<String>,
}

impl Ignored {
    /// What git ignores under `base`, which is the root the resolver's paths
    /// are relative to.
    pub fn read(base: &Path) -> Ignored {
        Ignored {
            entries: headwater_vcs::ignored(base),
        }
    }

    /// Whether git ignores `path`, a path relative to the same root.
    pub fn covers(&self, path: &str) -> bool {
        self.entries
            .iter()
            .any(|entry| match entry.strip_suffix('/') {
                Some(directory) => path.starts_with(entry.as_str()) || path == directory,
                None => path == entry,
            })
    }
}

/// One pattern of a declared scope, with the anchor kind that declared it.
#[derive(Clone, Debug)]
pub struct Member {
    pub anchor_kind: String,
    pub resolver: String,
    /// The pattern as the taxonomy wrote it, which is what a report names.
    pub written: String,
    /// The pattern after [`crate::anchors::normalize`], the same lexical pass
    /// the resolver applies to an anchor, or the reason it refused. Both
    /// [`Scope::contains`] and the walk read this form, so `./tools/**`,
    /// `tools\**` and `tools/**` are one pattern to both of them.
    pub pattern: Result<Pattern, String>,
    /// The kinds whose `governance` edges satisfy this entry, as written, and
    /// empty where an edge from any kind does (#2459).
    pub reached_by: Vec<String>,
    /// The file name that marks a folder of this entry as one unit, and
    /// `None` where the entry reads per file (#2460).
    pub marker: Option<String>,
}

/// The resolver whose anchor kinds cite a document from inside a file rather
/// than name the file from a document.
pub const CITATION_RESOLVER: &str = "comment-scan";

/// The resolver that walks the tree for a scope pattern of every resolver
/// that is not [`CITATION_RESOLVER`], and for that one too.
const SOURCE_TREE: &str = "source-tree";

impl Member {
    /// Whether this pattern says where to look for a citation rather than
    /// what a governance edge owes to reach.
    ///
    /// [HW-DR-0122](../../../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)
    /// rules that such a scope counts in no coverage reading, so
    /// [`crate::Graph::build`] keeps its reach out of [`crate::Graph::scope`].
    pub fn is_citation(&self) -> bool {
        self.resolver == CITATION_RESOLVER
    }

    /// The resolver this pattern is walked with, which is the anchor kind's
    /// own resolver except for a citation scope.
    ///
    /// `comment-scan` binds an anchor only for the document that asserts the
    /// edge, so it refuses every pattern on its own. A citation scope names
    /// files of the source tree, and the scan reads the files that walk
    /// returns, so the walk is the source tree's (HW-DR-0122). The mapping is
    /// here and not in the resolver, so `taxonomy validate`, which registers
    /// no `comment-scan`, and `headwater check`, which does, bind the one
    /// pattern to the one set of files.
    pub fn walker(&self) -> &str {
        match self.is_citation() {
            true => SOURCE_TREE,
            false => &self.resolver,
        }
    }
}

/// Every scope pattern the taxonomy declares, in declaration order.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub members: Vec<Member>,
    /// What the count leaves out. Empty unless a caller set it with
    /// [`Scope::ignoring`].
    pub ignored: Ignored,
}

/// What one scope pattern admits from the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reach {
    pub anchor_kind: String,
    /// The pattern as the taxonomy wrote it.
    pub pattern: String,
    /// The files the pattern matched, sorted and with no duplicate. Empty
    /// where the resolver bound nothing, which `taxonomy validate` refuses.
    pub entries: Vec<String>,
    /// The kinds whose `governance` edges satisfy this entry, and empty where
    /// an edge from any kind does. [`governed`] reads it.
    pub reached_by: Vec<String>,
    /// The file name that marks a folder of this entry as one unit, and
    /// `None` where the entry reads per file (#2460). [`Reach::unit_of`]
    /// reads it.
    pub marker: Option<String>,
}

/// One file of a citation scope that cites one minted identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Citation {
    /// The identifier the comment cites, which the claim store holds.
    pub identifier: String,
    /// The file, relative to the root the resolver's paths are relative to.
    pub path: String,
    /// The anchor kind whose scope admitted the file.
    pub anchor_kind: String,
}

impl Scope {
    /// The scope the resolved taxonomy declares, over every anchor kind.
    pub fn declared(declarations: &Declarations) -> Scope {
        Scope {
            members: declarations
                .anchors
                .iter()
                .flat_map(|anchor| {
                    anchor.scope.iter().map(|entry| Member {
                        anchor_kind: anchor.name.clone(),
                        resolver: anchor.resolver.clone(),
                        written: entry.pattern.clone(),
                        pattern: normalize(&entry.pattern)
                            .map(|normalized| Pattern::new(&normalized)),
                        reached_by: entry.reached_by.clone(),
                        marker: entry.marker.clone(),
                    })
                })
                .collect(),
            ignored: Ignored::default(),
        }
    }

    /// The same scope, counting no entry that `ignored` covers.
    pub fn ignoring(self, ignored: Ignored) -> Scope {
        Scope { ignored, ..self }
    }

    /// Whether no tree lies beside the taxonomy for this scope to count.
    ///
    /// `beside` is what [`tree_directories`] found at the root. The tree is
    /// absent only when the scope declares at least one pattern, `beside` is
    /// empty, and the root of every pattern is missing too: the literal
    /// directory a wildcard pattern walks from, or the file a literal pattern
    /// names. So a tree whose every pattern is misspelled is still a tree, and
    /// `taxonomy validate` refuses each pattern. A pattern the resolver cannot
    /// read at all is no evidence either way.
    pub fn tree_is_absent(&self, resolvers: &Resolvers, beside: &[String]) -> bool {
        !self.members.is_empty()
            && beside.is_empty()
            && !self.members.iter().any(|member| {
                let (Ok(pattern), Some(resolver)) =
                    (member.pattern.as_ref(), resolvers.get(member.walker()))
                else {
                    return false;
                };
                if pattern.is_literal() {
                    matches!(resolver.resolve(pattern.source()), Binding::Resolved { .. })
                } else {
                    let root = pattern.literal_prefix();
                    !root.is_empty() && resolver.names_directory(&root)
                }
            })
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Whether any scope pattern admits `path`, a path relative to the
    /// repository root.
    ///
    /// The path and the patterns both pass through the resolver's lexical
    /// normalization first, so this answers as [`Scope::reach`] does for
    /// every file the walk finds. The test is the pattern alone and walks
    /// nothing. A corpus exclusion is the walk's to apply, so a caller that
    /// holds one path and cares about exclusions asks the corpus as well.
    pub fn contains(&self, path: &str) -> bool {
        let Ok(path) = normalize(path) else {
            return false;
        };
        self.members.iter().any(|member| {
            member
                .pattern
                .as_ref()
                .is_ok_and(|pattern| pattern.matches(&path))
        })
    }

    /// The scope in two parts: the patterns of a citation scope, and every
    /// other pattern, each in declaration order. Only the second part is a
    /// governed scope, which every coverage reading counts (HW-DR-0122).
    pub fn split_citations(self) -> (Scope, Scope) {
        let (cited, governed) = self.members.into_iter().partition(Member::is_citation);
        (
            Scope {
                members: cited,
                ignored: self.ignored.clone(),
            },
            Scope {
                members: governed,
                ignored: self.ignored,
            },
        )
    }

    /// Each minted identifier that a file of a citation scope cites, once,
    /// sorted by identifier and then by file.
    ///
    /// The files are the ones [`Member::walker`] walks, and the anchor kind's
    /// own resolver reads them through [`crate::anchors::Resolver::citations`].
    /// A corpus that registers no such resolver, because its anchor kind
    /// declares no `pattern`, reads nothing, and neither does a pattern that
    /// matches no file, which [`Scope::unmatched`] reports.
    pub fn citations(&self, resolvers: &Resolvers) -> Vec<Citation> {
        let mut out = std::collections::BTreeSet::new();
        for member in self.members.iter().filter(|member| member.is_citation()) {
            let Some(reader) = resolvers.get(&member.resolver) else {
                continue;
            };
            let files = bind(member, resolvers, &self.ignored).unwrap_or_default();
            for (identifier, path) in reader.citations(&files) {
                out.insert(Citation {
                    identifier,
                    path,
                    anchor_kind: member.anchor_kind.clone(),
                });
            }
        }
        out.into_iter().collect()
    }

    /// Each pattern with the files its anchor kind's resolver matched.
    pub fn reach(&self, resolvers: &Resolvers) -> Vec<Reach> {
        self.members
            .iter()
            .map(|member| Reach {
                anchor_kind: member.anchor_kind.clone(),
                pattern: member.written.clone(),
                entries: bind(member, resolvers, &self.ignored).unwrap_or_default(),
                reached_by: member.reached_by.clone(),
                marker: member.marker.clone(),
            })
            .collect()
    }

    /// Each pattern that matches no file, with the reason.
    pub fn unmatched(&self, resolvers: &Resolvers) -> Vec<(String, String)> {
        self.members
            .iter()
            .filter_map(|member| match bind(member, resolvers, &self.ignored) {
                Ok(_) => None,
                Err(why) => Some((member.written.clone(), why)),
            })
            .collect()
    }

    /// The one decision about this scope read against the tree beside the
    /// taxonomy, which `taxonomy validate` and `headwater check` both take
    /// (#2099).
    ///
    /// `base` is the root the resolver's paths are relative to, `sources` the
    /// taxonomy sources the resolution read, and `own` the content
    /// directories of a package manifest at the root, as
    /// [`tree_directories`] takes them. `ignored` is what the count leaves
    /// out: `validate` passes what git ignores, and the check passes
    /// [`Ignored::default`], because [the check layer](../../../../docs/spec/check-layer.md) keeps every version control
    /// command off that loop. That is the one way the two answers can differ,
    /// and the `headwater check` contract states it.
    ///
    /// Where no tree stands beside the taxonomy, the count is skipped (owner
    /// ruling 2026-09-25, #951 and #1103). Otherwise the answer is each
    /// pattern that matches no entry, with the resolver's reason.
    pub fn coverage(
        self,
        resolvers: &Resolvers,
        base: &Path,
        sources: &[String],
        own: &[String],
        ignored: Ignored,
    ) -> Coverage {
        let beside = tree_directories(base, sources, own, &ignored);
        if self.tree_is_absent(resolvers, &beside) {
            Coverage::NoTree {
                patterns: self.members.len(),
            }
        } else {
            Coverage::Unmatched(self.ignoring(ignored).unmatched(resolvers))
        }
    }
}

/// What [`Scope::coverage`] found: the count skipped, or every pattern that
/// matches no entry of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// No tree stands beside the taxonomy, so the count of its `patterns` is
    /// skipped and nothing is refused.
    NoTree { patterns: usize },
    /// Each pattern that matches no entry, as the taxonomy wrote it, with the
    /// resolver's reason, in declaration order. Empty where every pattern
    /// matches.
    Unmatched(Vec<(String, String)>),
}

impl Coverage {
    /// The one-line notice both verbs print where the count is skipped, and
    /// `None` where it is not.
    pub fn notice(&self) -> Option<String> {
        match self {
            Coverage::NoTree { patterns } => {
                let noun = if *patterns == 1 {
                    "pattern"
                } else {
                    "patterns"
                };
                Some(format!(
                    "governed scope: no tree beside this taxonomy, so the coverage count of its \
                     {patterns} {noun} is skipped"
                ))
            }
            Coverage::Unmatched(_) => None,
        }
    }

    /// Each pattern that matches no entry, with the reason. Empty where the
    /// count is skipped.
    pub fn unmatched(&self) -> &[(String, String)] {
        match self {
            Coverage::NoTree { .. } => &[],
            Coverage::Unmatched(unmatched) => unmatched,
        }
    }
}

/// The directories at the top of `base` that could hold a tree, sorted.
///
/// This asks the root and never the scope, so a misspelled pattern cannot
/// hide a tree. A directory does not count when it is:
///
/// - the first segment of a taxonomy source in `sources`, the paths the
///   resolution read, because the taxonomy is not the tree it describes;
/// - a name in `own`, the directories the root's own package manifest names
///   under `contents`, because an authored package source at the root is the
///   taxonomy too, and an `examples/` it ships as content is its own (#1103);
/// - a dot-directory, because `.git`, `.github` and an editor's settings sit
///   beside a taxonomy published on its own as well as beside a tree;
/// - a directory git ignores, because a build output is not a tree.
///
/// A file at the top of the root does not count either, because a README and
/// a license sit beside a published taxonomy too. A pattern whose root is one
/// of these directories still makes the tree present, which
/// [`Scope::tree_is_absent`] decides.
pub fn tree_directories(
    base: &Path,
    sources: &[String],
    own: &[String],
    ignored: &Ignored,
) -> Vec<String> {
    let taxonomy: Vec<&str> = sources
        .iter()
        .filter_map(|source| {
            let source = source.trim_start_matches("./");
            source.split_once('/').map(|(first, _)| first)
        })
        .chain(own.iter().map(String::as_str))
        .collect();
    let Ok(entries) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut found: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .filter(|name| !taxonomy.contains(&name.as_str()))
        .filter(|name| !ignored.covers(&format!("{name}/")))
        .collect();
    found.sort();
    found
}

/// The files a `governance` edge that satisfies one scope entry matched, over
/// every edge of a graph.
///
/// This is the one reach test of the governed scope. `taxonomy audit` counts a
/// scope entry governed by it, and `relation.scope.ungoverned` refuses an
/// added entry that it does not hold, so the figure and the rule cannot
/// disagree about one path (#1573). The family is the test rather than a
/// relation name, because [the taxonomy model](../../../../docs/spec/taxonomy-model.md) closes the family set and a taxonomy names
/// its relations.
///
/// The test is per entry (#2459). An edge satisfies `reach` when it is onto
/// the entry's anchor kind and, where the entry lists kinds, its source
/// document's kind is admitted: `admits(kind, listed)` holds for a listed
/// kind. The caller passes that test, because the kind hierarchy is the check
/// crate's `Shape` and this crate cannot depend on it. An entry with no list
/// admits an edge from any kind, which is the reach of every entry before
/// kind lists.
pub fn governed<'a>(
    edges: &'a [crate::Edge],
    declarations: &Declarations,
    reach: &Reach,
    admits: impl Fn(&str, &str) -> bool,
) -> std::collections::BTreeSet<&'a str> {
    let anchor_kind = reach.anchor_kind.as_str();
    let governing: std::collections::BTreeSet<&str> = declarations
        .relations
        .iter()
        .filter(|relation| relation.family.as_deref() == Some("governance"))
        .map(|relation| relation.name.as_str())
        .collect();
    edges
        .iter()
        .filter(|edge| governing.contains(edge.declared.as_str()))
        .filter(|edge| reach.admits(&edge.source.kind, &admits))
        .filter_map(|edge| match &edge.target {
            crate::Target::Anchor {
                anchor_kind: kind,
                patterns,
                ..
            } if kind == anchor_kind => Some(patterns),
            _ => None,
        })
        .flatten()
        .flat_map(|member| member.matched.iter().map(String::as_str))
        .collect()
}

impl Reach {
    /// Whether an edge from a document of `kind` satisfies this entry: the
    /// entry lists no kind, or `admits(kind, listed)` holds for one it lists.
    pub fn admits(&self, kind: &str, admits: impl Fn(&str, &str) -> bool) -> bool {
        self.reached_by.is_empty() || self.reached_by.iter().any(|listed| admits(kind, listed))
    }

    /// Drop every entry git ignores, for a reach taken with nothing ignored.
    pub fn retain_unignored(&mut self, ignored: &Ignored) {
        self.entries.retain(|path| !ignored.covers(path));
    }

    /// The unit of `path` under this entry's marker: the deepest folder that
    /// holds `path` and a file named the marker which this entry admits.
    /// `None` where the entry declares no marker, or no such folder stands
    /// above the path, which is then read per file (#2460).
    ///
    /// The folder is named relative to the root the entries are relative to,
    /// with no trailing slash, and `.` names the root itself. A nested folder
    /// that holds the marker is its own unit, so a file belongs to one unit of
    /// one entry.
    pub fn unit_of(&self, path: &str) -> Option<String> {
        let marker = self.marker.as_deref()?;
        let mut folder = path;
        loop {
            let parent = folder.rfind('/').map(|at| &folder[..at]);
            let unit = parent.unwrap_or(".");
            let holds = |candidate: &str| {
                self.entries
                    .binary_search_by(|entry| entry.as_str().cmp(candidate))
                    .is_ok()
            };
            if holds(&marker_file(unit, marker)) {
                return Some(unit.to_string());
            }
            folder = parent?;
        }
    }

    /// The units of this entry, each with its files and whether any of them
    /// is governed, sorted by folder. Empty where the entry declares no
    /// marker. A file with no unit is in none of them.
    ///
    /// `governed` answers whether one file of the entry is governed. The
    /// caller passes the reach test it counts with, built on [`governed`], so
    /// `relation.scope.ungoverned` and every other reader of a unit agree on
    /// which units nothing reaches (#2460).
    pub fn units(&self, governed: impl Fn(&str) -> bool) -> Vec<Unit<'_>> {
        let Some(marker) = self.marker.as_deref() else {
            return Vec::new();
        };
        let mut by_folder: std::collections::BTreeMap<String, Vec<&str>> =
            std::collections::BTreeMap::new();
        for entry in &self.entries {
            if let Some(unit) = self.unit_of(entry) {
                by_folder.entry(unit).or_default().push(entry.as_str());
            }
        }
        by_folder
            .into_iter()
            .map(|(path, files)| Unit {
                reached: files.iter().any(|file| governed(file)),
                path,
                marker,
                files,
            })
            .collect()
    }
}

/// One unit of a scope entry that declares a marker: a folder that holds the
/// marker file, with the files of the entry whose deepest such folder it is
/// (#2460).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit<'a> {
    /// The folder, relative to the root, with no trailing slash, and `.` for
    /// the root.
    pub path: String,
    /// The marker's file name, as the entry wrote it.
    pub marker: &'a str,
    /// The files of the entry in the unit, the marker file among them, sorted.
    pub files: Vec<&'a str>,
    /// Whether a governance edge reaches at least one file of the unit. A unit
    /// that is not reached is one that nothing reaches. A reached unit can
    /// still hold ungoverned files, and it is partly reached then.
    pub reached: bool,
}

impl Unit<'_> {
    /// The path of the unit's marker file.
    pub fn marker_file(&self) -> String {
        marker_file(&self.path, self.marker)
    }

    /// How many folders deep the unit is, `0` for the root, so that of two
    /// units above one file the deeper one wins.
    pub fn depth(&self) -> usize {
        match self.path.as_str() {
            "." => 0,
            path => path.split('/').count(),
        }
    }
}

/// The path of the file named `marker` in the folder `unit`.
fn marker_file(unit: &str, marker: &str) -> String {
    match unit {
        "." => marker.to_string(),
        folder => format!("{folder}/{marker}"),
    }
}

fn bind(member: &Member, resolvers: &Resolvers, ignored: &Ignored) -> Result<Vec<String>, String> {
    let pattern = member.pattern.as_ref().map_err(Clone::clone)?;
    let Some(resolver) = resolvers.get(member.walker()) else {
        return Err(format!(
            "anchor kind `{}` names the resolver `{}`, and this engine carries none by that name",
            member.anchor_kind, member.resolver
        ));
    };
    let source = pattern.source();
    let matched = match resolver.resolve(source) {
        Binding::Resolved { matched, .. } if !matched.is_empty() => matched,
        Binding::Resolved { .. } => {
            return Err(format!("no entry in the source tree matches `{source}`"))
        }
        Binding::Unresolved(why) => return Err(why),
        Binding::Withheld { profile } => {
            return Err(format!(
                "the resolver `{}` withheld `{source}` under the export profile `{profile}`",
                member.resolver
            ))
        }
    };
    // A literal pattern resolves when the path exists, and a directory exists.
    // A scope counts files, so a directory would be one entry standing for
    // everything under it, or for nothing when it is empty. The resolver
    // answers which of the two a literal names, because a walk of
    // `<literal>/**` finds nothing under an empty directory either.
    if pattern.is_literal() && resolver.names_directory(source) {
        return Err(format!(
            "`{source}` names a directory, and a scope pattern admits files: write `{source}/**`"
        ));
    }
    let kept: Vec<String> = matched
        .into_iter()
        .filter(|path| !ignored.covers(path))
        .collect();
    if kept.is_empty() {
        return Err(format!(
            "every entry `{source}` matches is one git ignores, and the scope counts none of them"
        ));
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::AnchorKind;
    use headwater_census::walk::Corpus;
    use std::path::Path;

    /// A directory under the temporary directory that is removed when this value
    /// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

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

    impl AsRef<std::ffi::OsStr> for Scratch {
        fn as_ref(&self) -> &std::ffi::OsStr {
            self.0.as_os_str()
        }
    }

    /// A tree of two files under `tools/`, keyed on the case name, because the
    /// cases of one target run as threads of one process.
    fn tree(label: &str) -> Scratch {
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-graph-scope-{}-{label}",
            std::process::id()
        )));
        let _ = std::fs::remove_dir_all(&at);
        for file in ["tools/a.sh", "tools/site/b.py", "tools-old/c.sh"] {
            let path = at.join(file);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("the tree is made");
            std::fs::write(path, "").expect("the file writes");
        }
        at
    }

    fn scope(patterns: &[&str]) -> Scope {
        Scope::declared(&Declarations {
            relations: Vec::new(),
            anchors: vec![AnchorKind {
                name: "code_path".to_string(),
                resolver: "source-tree".to_string(),
                pattern: None,
                scope: patterns
                    .iter()
                    .map(|p| crate::declarations::ScopeEntry::pattern(p))
                    .collect(),
                span: Default::default(),
            }],
        })
    }

    fn resolvers(at: &Path) -> Resolvers {
        Resolvers::over(&Corpus::new(at.to_path_buf(), "."))
    }

    /// `contains` and `reach` answer one question, so a spelling the
    /// resolver normalizes is a spelling `contains` normalizes too.
    #[test]
    fn contains_agrees_with_reach_for_every_spelling_the_resolver_normalizes() {
        let at = tree("spellings");
        for spelling in ["tools/**", "./tools/**", "tools\\**"] {
            let scope = scope(&[spelling]);
            let reach = scope.reach(&resolvers(&at));
            assert_eq!(
                reach[0].entries,
                ["tools/a.sh", "tools/site/b.py"],
                "`{spelling}` reaches"
            );
            for path in &reach[0].entries {
                assert!(
                    scope.contains(path),
                    "`{spelling}` does not contain `{path}`"
                );
            }
            assert!(!scope.contains("tools-old/c.sh"), "`{spelling}`");
            // The path is normalized as well as the pattern, so a caller that
            // holds a path as a hook or a document writes it gets one answer.
            for path in ["./tools/a.sh", "tools\\site\\b.py", "tools//a.sh"] {
                assert!(
                    scope.contains(path),
                    "`{spelling}` does not contain `{path}`"
                );
            }
            assert!(!scope.contains("./tools-old/c.sh"), "`{spelling}`");
        }
        let _ = std::fs::remove_dir_all(&at);
    }

    /// A literal pattern that names a directory admits no file, so it is
    /// refused rather than counted as one entry of the denominator.
    #[test]
    fn a_literal_pattern_that_names_a_directory_is_refused_and_counts_nothing() {
        let at = tree("directory");
        for spelling in ["tools/", "tools"] {
            let scope = scope(&[spelling]);
            let resolvers = resolvers(&at);
            assert!(
                scope.reach(&resolvers)[0].entries.is_empty(),
                "`{spelling}`"
            );
            let refused = scope.unmatched(&resolvers);
            assert_eq!(refused.len(), 1, "`{spelling}`: {refused:?}");
            assert!(refused[0].1.contains("directory"), "{refused:?}");
            assert!(!scope.contains("tools/a.sh"));
        }
        // An empty directory has nothing under it, as a file has not, and it
        // is still a directory.
        std::fs::create_dir_all(at.join("tools/zz-empty")).expect("the directory is made");
        for spelling in ["tools/zz-empty", "./tools/zz-empty/"] {
            let scope = scope(&[spelling]);
            let resolvers = resolvers(&at);
            assert!(
                scope.reach(&resolvers)[0].entries.is_empty(),
                "`{spelling}`"
            );
            let refused = scope.unmatched(&resolvers);
            assert_eq!(refused.len(), 1, "`{spelling}`: {refused:?}");
            assert!(refused[0].1.contains("directory"), "{refused:?}");
        }
        // A literal file is an entry, and contains agrees.
        let scope = scope(&["./tools/a.sh"]);
        assert_eq!(scope.reach(&resolvers(&at))[0].entries, ["tools/a.sh"]);
        assert!(scope.contains("tools/a.sh"));
        let _ = std::fs::remove_dir_all(&at);
    }

    /// A scope counts only what git does not ignore, so a cache written on one
    /// host and absent on another moves no figure (#951, owner ruling
    /// 2026-09-25).
    #[test]
    fn an_entry_git_ignores_is_outside_the_count_and_a_pattern_of_only_such_entries_is_refused() {
        let at = tree("ignored");
        let cache = at.join("tools/site/__pycache__/b.cpython-312.pyc");
        std::fs::create_dir_all(cache.parent().expect("a parent")).expect("the cache is made");
        std::fs::write(&cache, "").expect("the cache writes");
        std::fs::write(at.join(".gitignore"), "__pycache__/\n").expect("the ignore file writes");
        let init = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&at)
            .status()
            .expect("git runs");
        assert!(init.success());

        // With nothing ignored, the walk admits the cache.
        let everything = scope(&["tools/**"]).reach(&resolvers(&at));
        assert_eq!(everything[0].entries.len(), 3, "{everything:?}");

        let ignored = Ignored::read(&at);
        let scope = scope(&["tools/**", "tools/site/__pycache__/**"]).ignoring(ignored.clone());
        let reach = scope.reach(&resolvers(&at));
        assert_eq!(reach[0].entries, ["tools/a.sh", "tools/site/b.py"]);
        assert!(reach[1].entries.is_empty(), "{reach:?}");
        let refused = scope.unmatched(&resolvers(&at));
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(refused[0].0, "tools/site/__pycache__/**");
        assert!(refused[0].1.contains("ignore"), "{refused:?}");

        // A reach taken with nothing ignored drops the same entry afterward.
        let mut late = everything;
        for reach in &mut late {
            reach.retain_unignored(&ignored);
        }
        assert_eq!(late[0].entries, ["tools/a.sh", "tools/site/b.py"]);
        let _ = std::fs::remove_dir_all(&at);
    }

    /// Where git ignores the root itself, it answers with the one entry `./`,
    /// and that covers no path of the tree. A scratch root under a build
    /// output is the usual case, and a walk that read `./` as everything would
    /// find nothing in it (#2524).
    #[test]
    fn a_root_that_git_ignores_ignores_no_path_of_its_own() {
        let at = tree("ignored-root");
        let init = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&at)
            .status()
            .expect("git runs");
        assert!(init.success());
        std::fs::write(at.join(".gitignore"), "tools/\n").expect("the ignore file writes");
        let ignored = Ignored::read(&at.join("tools"));
        assert_eq!(ignored.entries, ["./"], "git names the root");
        assert!(!ignored.covers("a.sh"), "{ignored:?}");
        assert!(!ignored.covers("site"), "{ignored:?}");
        let _ = std::fs::remove_dir_all(&at);
    }

    /// A taxonomy with no tree beside it has nothing to count, so the scope
    /// says the tree is absent rather than calling every pattern unmatched
    /// (#951, owner ruling 2026-09-25). Whether a tree is there is asked of
    /// the root, never of the patterns: a tree whose every pattern is
    /// misspelled is still a tree, and each pattern is refused.
    #[test]
    fn a_scope_has_no_tree_beside_it_only_where_the_root_holds_none() {
        let none = Ignored::default();

        // A tree is there, and no pattern names a root that exists in it.
        let at = tree("absent");
        let over_tree = resolvers(&at);
        let beside = tree_directories(&at, &[], &[], &none);
        assert_eq!(beside, ["tools", "tools-old"]);
        for patterns in [&["tool/**"][..], &["engine/**", "site/**", "README.md"]] {
            assert!(
                !scope(patterns).tree_is_absent(&over_tree, &beside),
                "{patterns:?} beside a tree"
            );
        }
        let _ = std::fs::remove_dir_all(&at);

        // The root of a taxonomy published on its own: the taxonomy's own
        // sources and content directories, dot-directories, top-level files, and a directory git
        // ignores.
        let bare = Scratch(
            std::env::temp_dir().join(format!("headwater-graph-scope-{}-bare", std::process::id())),
        );
        let _ = std::fs::remove_dir_all(&bare);
        for file in [
            ".headwater/overlay.yml",
            ".github/workflows/ci.yml",
            "README.md",
            "bundles/one/bundle.yml",
            "build/out.txt",
        ] {
            let path = bare.join(file);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("the root is made");
            std::fs::write(path, "").expect("the file writes");
        }
        // The sources `validate` reads sit under `.headwater/`, and `bundles/`
        // is a directory the root's own manifest names under `contents`
        // (#1103).
        let sources = vec![".headwater/overlay.yml".to_string()];
        let own = vec!["bundles".to_string()];
        let ignored = Ignored {
            entries: vec!["build/".to_string()],
        };
        assert_eq!(
            tree_directories(&bare, &sources, &[], &ignored),
            ["bundles"],
            "a directory no manifest names is a tree"
        );
        let beside = tree_directories(&bare, &sources, &own, &ignored);
        assert!(beside.is_empty(), "{beside:?}");
        let over_bare = resolvers(&bare);
        assert!(scope(&["tool/**"]).tree_is_absent(&over_bare, &beside));
        // A pattern whose root is there makes the tree present, even under a
        // dot-directory.
        assert!(!scope(&[".github/**"]).tree_is_absent(&over_bare, &beside));
        assert!(
            !scope(&[]).tree_is_absent(&over_bare, &beside),
            "no scope claims no tree"
        );
        // One directory that is not the taxonomy's makes a tree.
        assert_eq!(tree_directories(&bare, &sources, &own, &none), ["build"]);
        let _ = std::fs::remove_dir_all(&bare);
    }

    fn marked(marker: Option<&str>, entries: &[&str]) -> Reach {
        let mut entries: Vec<String> = entries.iter().map(|e| e.to_string()).collect();
        entries.sort();
        Reach {
            anchor_kind: "code_path".to_string(),
            pattern: "**".to_string(),
            entries,
            reached_by: Vec::new(),
            marker: marker.map(str::to_string),
        }
    }

    /// The unit of a file is the deepest folder above it that holds the
    /// marker, a nested module is its own unit, the root is `.`, and a file
    /// with no marker above it has no unit (#2460).
    #[test]
    fn a_unit_is_the_deepest_folder_that_holds_the_marker() {
        let reach = marked(
            Some("pom.xml"),
            &[
                "pom.xml",
                "Root.java",
                "a/pom.xml",
                "a/src/A.java",
                "a/sub/pom.xml",
                "a/sub/S.java",
                "b/B.java",
            ],
        );
        assert_eq!(reach.unit_of("a/src/A.java").as_deref(), Some("a"));
        assert_eq!(reach.unit_of("a/pom.xml").as_deref(), Some("a"));
        assert_eq!(reach.unit_of("a/sub/S.java").as_deref(), Some("a/sub"));
        assert_eq!(reach.unit_of("b/B.java").as_deref(), Some("."));
        assert_eq!(reach.unit_of("Root.java").as_deref(), Some("."));
        let units = reach.units(|file| file == "a/src/A.java");
        let read: Vec<(&str, Vec<&str>, bool, usize)> = units
            .iter()
            .map(|unit| {
                (
                    unit.path.as_str(),
                    unit.files.clone(),
                    unit.reached,
                    unit.depth(),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                (".", vec!["Root.java", "b/B.java", "pom.xml"], false, 0),
                ("a", vec!["a/pom.xml", "a/src/A.java"], true, 1),
                ("a/sub", vec!["a/sub/S.java", "a/sub/pom.xml"], false, 2),
            ]
        );
        assert_eq!(units[2].marker_file(), "a/sub/pom.xml");
        assert_eq!(units[0].marker_file(), "pom.xml");
    }

    /// A marker the entry does not admit marks nothing, and an entry with no
    /// marker has no unit at all.
    #[test]
    fn a_file_with_no_admitted_marker_above_it_has_no_unit() {
        let reach = marked(Some("pom.xml"), &["a/A.java", "b/pom.xml", "b/B.java"]);
        assert_eq!(reach.unit_of("a/A.java"), None);
        assert_eq!(reach.unit_of("b/B.java").as_deref(), Some("b"));
        let plain = marked(None, &["b/pom.xml", "b/B.java"]);
        assert_eq!(plain.unit_of("b/B.java"), None);
        assert!(plain.units(|_| false).is_empty());
    }
}
