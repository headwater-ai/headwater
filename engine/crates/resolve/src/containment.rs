// SPDX-License-Identifier: Apache-2.0
//! Whether a declared path stays inside the directory it is read from.
//!
//! A taxonomy and a consumer declaration name paths that the engine later joins
//! to the repository root and reads or writes: a shelf path, the corpus root, a
//! projection output, a path a language regime lists outside the corpus root.
//! HW-DR-0084 clause 2 refuses an absolute path and a path that climbs out of
//! the repository, and #1967 holds every declared path to that rule. This is
//! the one test each reader runs, so that resolve, the lock reader and the
//! writers of `generate` and `new` cannot disagree about one path.
//!
//! Two tests run in order. [`escapes`] is lexical: it opens no file, so a
//! refused path is refused before anything outside the tree is read. A path
//! that passes it can still pass through a symbolic link out of the
//! repository, so [`leads_out`] then follows every link on the literal part
//! of the path and refuses one that leads outside (HW-DR-0141, the owner's
//! ruling "Resolve and refuse", 2026-12-07). [`linked_out`] runs it over each
//! shelf path and projection output of a taxonomy, for the lock reader and
//! for `taxonomy resolve`.

use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// How a declared path leaves the directory it is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escape {
    /// The path starts at `/`, at `\`, or at a drive such as `C:`, so a join
    /// to the root discards the root.
    Absolute,
    /// Counted component by component, the `..` segments climb above the
    /// directory the path starts at.
    Climbs,
}

impl Escape {
    /// The clause a refusal states after the path.
    pub fn reason(self) -> &'static str {
        match self {
            Escape::Absolute => {
                "which is absolute, and a declared path is read from the repository root"
            }
            Escape::Climbs => "which climbs above the repository root with `..`",
        }
    }
}

/// How `path` leaves the directory it is read from, and nothing when it stays
/// inside it.
///
/// Git accepts `x/../y` and refuses a path that climbs above the root, so the
/// depth is counted component by component rather than by a search for `..`.
/// An empty path and `.` name the directory itself, which is inside it.
pub fn escapes(path: &str) -> Option<Escape> {
    let bytes = path.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if path.starts_with('/') || path.starts_with('\\') || drive {
        return Some(Escape::Absolute);
    }
    let mut depth = 0usize;
    for component in path.split(['/', '\\']) {
        match component {
            "" | "." => {}
            ".." => match depth.checked_sub(1) {
                Some(up) => depth = up,
                None => return Some(Escape::Climbs),
            },
            _ => depth += 1,
        }
    }
    None
}

/// A declared path whose literal part passes through a symbolic link that
/// leads outside the repository, or through one that cannot be followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedOut {
    /// The shortest literal prefix of the path that leads outside, relative
    /// to the root and spelled with `/`. Its last segment is the link.
    pub link: String,
    /// The text of that link as `read_link` returns it, with `\` written as
    /// `/`. `None` where the prefix is not a link that can be read.
    pub target: Option<String>,
    /// Whether the link leads outside or cannot be followed at all.
    pub lead: Lead,
}

/// What [`leads_out`] found at the link it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// The link leads outside the repository, to a place that exists or to
    /// one that does not exist yet.
    Outside,
    /// A loop of links, a chain of more than [`LINK_HOPS`] links, or a link
    /// that cannot be read. No reader can read such a path.
    Unfollowable,
}

impl LinkedOut {
    /// The clause a refusal states after the path, naming the link.
    pub fn reason(&self) -> String {
        let link = &self.link;
        match (self.lead, &self.target) {
            (Lead::Outside, Some(target)) => format!(
                "and `{link}` is a symbolic link to `{target}`, which leads outside the repository"
            ),
            (Lead::Outside, None) => {
                format!("and `{link}` leads outside the repository through a symbolic link")
            }
            (Lead::Unfollowable, _) => format!(
                "and `{link}` is a symbolic link that cannot be followed: a loop, a chain of \
                 more than {LINK_HOPS} links, or a link that cannot be read"
            ),
        }
    }
}

/// Where `path`, read from the repository `root`, passes through a symbolic
/// link out of the repository, and nothing when it stays inside it.
///
/// Only the literal prefix is read: the segments before the first one that
/// holds `*`, `?`, `[` or `{`. Every link on that prefix is followed, whether
/// or not its target exists, so the text of a link decides and not what is
/// outside the repository today: a dangling link whose text leads outside is
/// refused, and one whose text leads inside passes (HW-DR-0141, the rule of
/// #1367). A path that [`escapes`] refuses is that test's to report, and a
/// root that cannot be made canonical leaves the lexical answer standing.
///
/// No canonical path leaves this function. The link is the prefix as
/// declared, and the target is the link's own text, both with `/`.
pub fn leads_out(root: &Path, path: &str) -> Option<LinkedOut> {
    if escapes(path).is_some() {
        return None;
    }
    let segments: Vec<&str> = path
        .split(['/', '\\'])
        .take_while(|segment| !segment.contains(['*', '?', '[', '{']))
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect();
    if segments.is_empty() {
        return None;
    }
    let canonical_root = root.canonicalize().ok()?;
    let joined = |count: usize| -> PathBuf {
        segments[..count]
            .iter()
            .fold(root.to_path_buf(), |at, segment| at.join(segment))
    };
    let outside = |count: usize| -> Option<Lead> {
        let start = std::path::absolute(joined(count)).ok()?;
        match physical(&start).map(|resolved| settled(&resolved)) {
            None => Some(Lead::Unfollowable),
            Some(resolved) if resolved.starts_with(&canonical_root) => None,
            Some(_) => Some(Lead::Outside),
        }
    };
    // The whole prefix first, so a path that stays inside costs one walk.
    outside(segments.len())?;
    let (count, lead) = (1..=segments.len()).find_map(|count| Some((count, outside(count)?)))?;
    let at = joined(count);
    let target = std::fs::symlink_metadata(&at)
        .ok()
        .filter(|meta| meta.file_type().is_symlink())
        .and_then(|_| std::fs::read_link(&at).ok())
        .map(|text| text.to_string_lossy().replace('\\', "/"));
    Some(LinkedOut {
        link: segments[..count].join("/"),
        target,
        lead,
    })
}

/// Each shelf path and each projection output that `taxonomy` declares and
/// that leads out of the repository at `root` through a symbolic link, as the
/// key that declares it, the path as declared and what [`leads_out`] found,
/// in the order the taxonomy declares them.
///
/// The lock reader runs this before any verb reads a declared path, and
/// `taxonomy resolve` runs it before it writes a lock, so the two cannot
/// disagree about one tree (HW-DR-0141).
pub fn linked_out(root: &Path, taxonomy: &Mapping) -> Vec<(String, String, LinkedOut)> {
    let text = |body: &Mapping, key: &str| -> Option<String> {
        body.get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
    };
    let mut out = Vec::new();
    if let Some(shelves) = taxonomy.get("shelves").and_then(|node| node.value.as_map()) {
        for entry in shelves {
            let Some(body) = entry.value.value.as_map() else {
                continue;
            };
            for path in crate::shelf_path::paths(body) {
                if let Some(found) = leads_out(root, path) {
                    let at = format!("shelves.{}.path", entry.key.value);
                    out.push((at, path.to_string(), found));
                }
            }
        }
    }
    if let Some(items) = taxonomy
        .get("projections")
        .and_then(|node| node.value.as_seq())
    {
        for (index, item) in items.iter().enumerate() {
            let Some(output) = item.value.as_map().and_then(|body| text(body, "output")) else {
                continue;
            };
            if let Some(found) = leads_out(root, &output) {
                out.push((format!("projections.{index}.output"), output, found));
            }
        }
    }
    out
}

/// `path` with the longest leading part that exists made canonical and the
/// rest joined back on by name, or `path` itself where no part of it exists.
///
/// [`physical`] follows every symlink but keeps each name as the path spelled
/// it, and on Windows a name can differ from the canonical one with no link
/// between them. `C:\Users\RUNNER~1` and `\\?\C:\Users\runneradmin` are one
/// directory: the first is the short name that `std::env::temp_dir()` returns
/// on a runner, and the second is what `canonicalize` returns for it. The
/// verbatim `\\?\` prefix makes every non-canonical root differ as well, so
/// before this a path under a root such as `.` was outside the repository on
/// Windows (#1601). The part [`physical`] resolved has no link left in it, so
/// on a host where a name has one spelling this changes nothing.
pub fn settled(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|at| {
            let canonical = at.canonicalize().ok()?;
            Some(canonical.join(path.strip_prefix(at).ok()?))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

/// The most symlinks [`physical`] follows in one path, as `SYMLOOP_MAX` is
/// on Linux.
pub const LINK_HOPS: usize = 40;

/// Where the absolute `path` leads on disk, with every symlink followed,
/// whether or not anything is at its target. The part that exists is read as
/// the filesystem reads it, and the rest is joined on by name. A symlink whose
/// target is missing is followed to that target, and a relative target is
/// read against the directory that holds the link. `None` for a link that
/// cannot be read and for more than [`LINK_HOPS`] links, which a loop is.
/// A `..` climbs the directory the path has reached, which is on disk, until
/// a part is missing, and then it takes that part back off by name.
pub fn physical(path: &Path) -> Option<PathBuf> {
    use std::path::Component;

    let mut pending: Vec<std::ffi::OsString> = Vec::new();
    let mut at = PathBuf::new();
    let mut hops = 0;
    let mut queue: std::collections::VecDeque<PathBuf> = path
        .components()
        .map(|part| PathBuf::from(part.as_os_str()))
        .collect();
    while let Some(part) = queue.pop_front() {
        match part.components().next() {
            Some(Component::Prefix(_) | Component::RootDir) => at.push(part),
            Some(Component::CurDir) | None => {}
            Some(Component::ParentDir) => match pending.pop() {
                Some(_) => {}
                None => {
                    at.pop();
                }
            },
            Some(Component::Normal(name)) => {
                if !pending.is_empty() {
                    pending.push(name.to_os_string());
                    continue;
                }
                let next = at.join(name);
                match std::fs::symlink_metadata(&next) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        hops += 1;
                        if hops > LINK_HOPS {
                            return None;
                        }
                        let target = std::fs::read_link(&next).ok()?;
                        for part in target.components().rev() {
                            queue.push_front(PathBuf::from(part.as_os_str()));
                        }
                    }
                    Ok(_) => at = next,
                    Err(_) => pending.push(name.to_os_string()),
                }
            }
        }
    }
    Some(pending.into_iter().fold(at, |at, name| at.join(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_inside_the_root_stays() {
        for path in [
            "docs/decisions/**",
            "docs",
            ".",
            "",
            "docs/../site/**",
            "./docs",
            "{shelf}/README.md",
        ] {
            assert_eq!(escapes(path), None, "{path}");
        }
    }

    #[test]
    fn an_absolute_path_escapes() {
        for path in ["/abs/**", "/etc", "/proc/self", "\\share", "C:/x", "c:x"] {
            assert_eq!(escapes(path), Some(Escape::Absolute), "{path}");
        }
    }

    #[test]
    fn a_climbing_path_escapes() {
        for path in [
            "..",
            "../sibling/**",
            "docs/../../x",
            "{shelf}/../../../pwned-rel.md",
            "docs\\..\\..\\x",
            "./..",
        ] {
            assert_eq!(escapes(path), Some(Escape::Climbs), "{path}");
        }
    }

    /// A directory symlink at `at` to `target`, spelled with `/` or as an
    /// absolute path of this host. Windows makes a directory link, which its
    /// runner allows (HW-OBL-0275).
    fn link(target: &str, at: &Path) {
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, at);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_dir(target.replace('/', "\\"), at);
        made.unwrap_or_else(|error| panic!("the link {} is made: {error}", at.display()));
    }

    /// A repository root and a sibling directory outside it, in a scratch
    /// directory of the case's own that is removed when the case ends, failed
    /// or not.
    struct Scratch {
        top: PathBuf,
        root: PathBuf,
        outside: PathBuf,
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.top);
        }
    }

    fn scratch(case: &str) -> Scratch {
        let top = std::env::temp_dir().join(format!(
            "headwater-containment-{}-{case}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&top);
        let (root, outside) = (top.join("repo"), top.join("outside"));
        std::fs::create_dir_all(root.join("docs")).expect("the root is made");
        std::fs::create_dir_all(&outside).expect("the outside is made");
        Scratch { top, root, outside }
    }

    #[test]
    fn a_link_is_followed_to_decide() {
        let scratch = scratch("followed");
        let (root, outside) = (&scratch.root, &scratch.outside);
        let out = outside.to_string_lossy().into_owned();
        link("../docs", &root.join("docs/inside"));
        link(&out, &root.join("docs/out"));
        link(&format!("{out}/not-yet"), &root.join("docs/dangling-out"));
        link("../staging", &root.join("docs/dangling-in"));
        link("loop", &root.join("docs/loop"));
        // A name spelled like a pattern. `docs/[x]/**` matches `docs/x`, which
        // is inside, so the segment is a pattern and not the link it spells.
        std::fs::create_dir_all(root.join("docs/x")).expect("a directory");
        link(&out, &root.join("docs/[x]"));

        for path in [
            "docs/[x]/**",
            "docs",
            "docs/inside/**",
            "docs/dangling-in/**",
            "docs/missing/x.md",
            "{shelf}/README.md",
            "docs/*/out/**",
            ".",
        ] {
            assert_eq!(leads_out(root, path), None, "{path}");
        }
        // A path the lexical test refuses is that test's to report.
        assert_eq!(leads_out(root, "../outside"), None);

        for (path, link_at, target, lead) in [
            ("docs/out/**", "docs/out", Some(out.clone()), Lead::Outside),
            ("docs/out", "docs/out", Some(out.clone()), Lead::Outside),
            (
                "./docs/out/x/*.md",
                "docs/out",
                Some(out.clone()),
                Lead::Outside,
            ),
            (
                "docs/dangling-out/**",
                "docs/dangling-out",
                Some(format!("{out}/not-yet")),
                Lead::Outside,
            ),
            (
                "docs/loop/**",
                "docs/loop",
                Some("loop".to_string()),
                Lead::Unfollowable,
            ),
        ] {
            let found = leads_out(root, path).unwrap_or_else(|| panic!("{path} leads out"));
            assert_eq!(found.link, link_at, "{path}");
            assert_eq!(
                found.target.map(|text| text.replace('\\', "/")),
                target.map(|text| text.replace('\\', "/")),
                "{path}"
            );
            assert_eq!(found.lead, lead, "{path}");
        }
        assert!(
            !outside.join("not-yet").exists(),
            "following a dangling link creates nothing"
        );
    }

    /// The first link that leads out is named, not the first link on the
    /// path: `docs/hop` leads inside to `docs/next`, which leads out.
    #[test]
    fn the_link_that_leads_out_is_named() {
        let scratch = scratch("named");
        let (root, outside) = (&scratch.root, &scratch.outside);
        std::fs::create_dir_all(root.join("docs/real")).expect("a directory");
        link(&outside.to_string_lossy(), &root.join("docs/real/out"));
        link("real", &root.join("docs/hop"));
        let found = leads_out(root, "docs/hop/out/**").expect("it leads out");
        assert_eq!(found.link, "docs/hop/out");
        assert_eq!(found.lead, Lead::Outside);
    }

    #[test]
    fn linked_out_names_each_shelf_and_projection_key() {
        let scratch = scratch("walk");
        let (root, outside) = (&scratch.root, &scratch.outside);
        link(&outside.to_string_lossy(), &root.join("docs/probes"));
        let taxonomy = headwater_yaml::load(
            "shelves:\n  probes:\n    path: docs/probes/**\n  notes:\n    path: docs/notes/**\n  \
             listed:\n    path: [svc/probes/**, docs/probes/**]\n\
             projections:\n  - output: \"{shelf}/README.md\"\n  - output: docs/probes/index.md\n",
        )
        .expect("the taxonomy loads");
        let map = taxonomy.value.as_map().expect("a mapping");
        let keys: Vec<(String, String)> = linked_out(root, map)
            .into_iter()
            .map(|(key, path, _)| (key, path))
            .collect();
        assert_eq!(
            keys,
            vec![
                (
                    "shelves.probes.path".to_string(),
                    "docs/probes/**".to_string()
                ),
                (
                    "shelves.listed.path".to_string(),
                    "docs/probes/**".to_string()
                ),
                (
                    "projections.1.output".to_string(),
                    "docs/probes/index.md".to_string()
                ),
            ]
        );
    }
}
