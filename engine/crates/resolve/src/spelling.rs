//! How the resolver spells a path it writes for a reader or for the lock.
//!
//! A lock records the name of each source, and a refusal names the file it is
//! about. Both are read on every platform, and both are compared with names a
//! person or another platform wrote. `Path::display()` writes the separator of
//! the host, so on Windows it writes `\` and the committed lock, written with
//! `/`, reads as stale (HW-OBL-0275, the `separator` class). Every name this
//! crate writes from a path goes through [`slash`], which writes `/` on every
//! platform.

use std::path::{Component, Path};

/// `path` with `/` between its components, on every platform.
///
/// A drive or share prefix is kept as written, and a root is one `/`. So
/// `C:\x\y` is `C:/x/y`, and `/x/y` and `x/y` stay as they are. A `.` inside
/// the path is dropped, as [`Path::components`] drops it, and a `..` is kept:
/// a caller that resolves `..` does so before it calls this.
pub fn slash(path: &Path) -> String {
    let mut out = String::new();
    for part in path.components() {
        match part {
            Component::Prefix(prefix) => out.push_str(&prefix.as_os_str().to_string_lossy()),
            Component::RootDir => out.push('/'),
            other => {
                if !out.is_empty() && !out.ends_with('/') {
                    out.push('/');
                }
                out.push_str(&other.as_os_str().to_string_lossy());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::slash;
    use std::path::{Path, PathBuf};

    /// A path built by `push` carries the host's separator between its parts,
    /// which is `\` on Windows. The name is `/` on every platform.
    #[test]
    fn a_path_built_from_components_is_spelled_with_a_slash() {
        let mut path = PathBuf::from(".headwater");
        path.push("packages");
        path.push("acme-fixture");
        path.push("bundles");
        path.push("alpha");
        path.push("bundle.yml");
        let name = slash(&path);
        assert_eq!(
            name,
            ".headwater/packages/acme-fixture/bundles/alpha/bundle.yml"
        );
        assert!(!name.contains('\\'), "{name}");
    }

    #[test]
    fn a_root_is_one_slash_and_a_relative_path_has_none_in_front() {
        assert_eq!(slash(Path::new("/x/y")), "/x/y");
        assert_eq!(slash(Path::new("x/y")), "x/y");
        assert_eq!(slash(Path::new("x//./y")), "x/y");
        assert_eq!(slash(Path::new("../x")), "../x");
        assert_eq!(slash(Path::new("")), "");
    }

    /// The Windows forms, which only a Windows run can parse into a prefix.
    #[cfg(windows)]
    #[test]
    fn a_drive_is_kept_and_its_separators_become_slashes() {
        assert_eq!(slash(Path::new(r"C:\x\y")), "C:/x/y");
        assert_eq!(slash(Path::new(r"x\y\z.yml")), "x/y/z.yml");
    }
}
