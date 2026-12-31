// SPDX-License-Identifier: Apache-2.0
//! The generated files of another repository that this repository holds
//! (#2557).
//!
//! A hub generates a rule file from one of its pages, and a tool of the
//! organization delivers the file to each consumer with the same bytes. No
//! declaration of the consumer writes that path, so `headwater generate`
//! reported the file as a marked file that nothing writes. A consumer states
//! each such file and the package of the hub that wrote it:
//!
//! ```yaml
//! delivered:
//!   - path: .github/instructions/python.instructions.md
//!     by: acme/hub
//! ```
//!
//! The marker of a delivered file names no writer, and a name in the marker
//! would let a file vouch for itself. So the consumer vouches, in its own
//! declaration, and each entry names one file. A pattern would be a standing
//! exemption for files that nobody named.
//!
//! Which files another repository delivered is a fact about this repository,
//! which a hub cannot know, so the block is read from the consumer declaration
//! and is not a source of the lock, as [`crate::descriptor`] is not.
//!
//! This module reads the shape. `headwater generate` holds each entry to the
//! tree: the package is installed, the path holds a marked file, and no
//! declaration of this repository writes the path.

use headwater_yaml::Mapping;

/// The top-level key of the consumer declaration that holds the entries.
pub const DELIVERED: &str = "delivered";

/// One file that the declaration states another repository generated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivered {
    /// The path of the file, as `headwater generate --check` prints the path
    /// of a marked file, with forward slashes.
    pub path: String,
    /// The name of the package of the hub that wrote the file.
    pub by: String,
    /// Whether a package of that name is installed under
    /// `.headwater/packages/`. [`crate::package::consumer`] fills it. It is a
    /// reading and not a refusal there, because `taxonomy vendor` reads the
    /// declaration before it installs the package.
    pub installed: bool,
}

/// The characters that make a path a pattern.
const PATTERN: [char; 6] = ['*', '?', '[', ']', '{', '}'];

/// The entries the declaration states, in the order written, or the sentence
/// that refuses the block. No block is no entry, which is the reading of an
/// engine that had no such key.
///
/// Every other form is refused and none is read as no entry: an entry with a
/// misspelled key would otherwise fail later, on a line about the file that
/// says nothing about the key.
pub fn stated(declaration: &Mapping) -> Result<Vec<Delivered>, String> {
    const FORM: &str = "write each entry as a mapping with a `path` and a `by`, or remove the key";
    let Some(node) = declaration.get(DELIVERED) else {
        return Ok(Vec::new());
    };
    let Some(items) = node.value.as_seq() else {
        return Err(format!(
            "`{DELIVERED}` is a list of entries, and this value is not a list; {FORM}"
        ));
    };
    if items.is_empty() {
        return Err(format!("`{DELIVERED}` is an empty list; {FORM}"));
    }
    let mut entries: Vec<Delivered> = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let at = format!("`{DELIVERED}[{index}]`");
        let Some(entry) = item.value.as_map() else {
            return Err(format!("{at} is not a mapping; {FORM}"));
        };
        if let Some(other) = entry
            .iter()
            .find(|member| !["path", "by"].contains(&member.key.value.as_str()))
        {
            return Err(format!(
                "{at} holds `{}`, which is not a key this engine reads, because an entry takes \
                 `path` and `by` alone; {FORM}",
                other.key.value
            ));
        }
        let path = member(entry, "path").map_err(|why| format!("{at} {why}; {FORM}"))?;
        let by = member(entry, "by").map_err(|why| format!("{at} {why}; {FORM}"))?;
        if let Some(found) = path.chars().find(|one| PATTERN.contains(one)) {
            return Err(format!(
                "{at} has `path: {path}`, which holds `{found}`, and an entry names one file \
                 and never a pattern; write one entry for each file"
            ));
        }
        if path.starts_with('/') || path.contains('\\') || path.ends_with('/') {
            return Err(format!(
                "{at} has `path: {path}`, which is not the path of one file below the \
                 repository, written with forward slashes; write the path as `headwater \
                 generate --check` prints it"
            ));
        }
        if let Some(first) = entries.iter().find(|earlier| earlier.path == path) {
            return Err(format!(
                "{at} names `{path}`, which an earlier entry names with `by: {}`, and one file \
                 has one writer; remove one of the two entries",
                first.by
            ));
        }
        entries.push(Delivered {
            path,
            by,
            installed: false,
        });
    }
    Ok(entries)
}

/// The text of one member of an entry, which is a scalar that is not empty. A
/// plain null names nothing, so it is refused as an absent member is (#2910).
fn member(entry: &Mapping, key: &str) -> Result<String, String> {
    let Some(node) = entry.get(key) else {
        return Err(format!("has no `{key}`"));
    };
    match node.value.as_scalar() {
        Some(scalar) if headwater_yaml::core_schema::as_null(scalar) => {
            Err(format!("has no `{key}`"))
        }
        Some(scalar) if !scalar.text.trim().is_empty() => Ok(scalar.text.clone()),
        _ => Err(format!("has a `{key}` that is not one line of text")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(source: &str) -> Result<Vec<Delivered>, String> {
        let loaded = headwater_yaml::load(source).expect("the declaration loads");
        stated(loaded.value.as_map().expect("a mapping"))
    }

    #[test]
    fn a_declaration_with_no_block_states_no_entry() {
        assert_eq!(read("corpus:\n  root: docs\n"), Ok(Vec::new()));
    }

    #[test]
    fn each_entry_is_read_in_the_order_written_and_none_is_installed_yet() {
        let entries = read(
            "delivered:\n  - path: .github/instructions/a.instructions.md\n    by: acme/hub\n  - by: acme/other\n    path: docs/b.md\n",
        )
        .expect("the block reads");
        let read: Vec<(&str, &str, bool)> = entries
            .iter()
            .map(|one| (one.path.as_str(), one.by.as_str(), one.installed))
            .collect();
        assert_eq!(
            read,
            [
                (".github/instructions/a.instructions.md", "acme/hub", false),
                ("docs/b.md", "acme/other", false),
            ]
        );
    }

    /// A quoted `"~"` is text that the author wrote, and not a null.
    #[test]
    fn a_quoted_tilde_is_text() {
        let entries =
            read("delivered:\n  - path: \"~\"\n    by: 'null'\n").expect("the block reads");
        assert_eq!((&*entries[0].path, &*entries[0].by), ("~", "null"));
    }

    #[test]
    fn every_other_form_is_refused_and_the_sentence_names_the_entry() {
        let forms = [
            ("delivered: true\n", "this value is not a list"),
            ("delivered: {path: a.md, by: acme/hub}\n", "not a list"),
            ("delivered: []\n", "`delivered` is an empty list"),
            ("delivered:\n  - a/b.md\n", "`delivered[0]` is not a mapping"),
            ("delivered:\n  - path: a/b.md\n", "`delivered[0]` has no `by`"),
            ("delivered:\n  - by: acme/hub\n", "`delivered[0]` has no `path`"),
            (
                "delivered:\n  - path:\n    by: acme/hub\n",
                "`delivered[0]` has no `path`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by:\n",
                "`delivered[0]` has no `by`",
            ),
            (
                "delivered:\n  - path: ~\n    by: acme/hub\n",
                "`delivered[0]` has no `path`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: ~\n",
                "`delivered[0]` has no `by`",
            ),
            (
                "delivered:\n  - path: null\n    by: acme/hub\n",
                "`delivered[0]` has no `path`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: null\n",
                "`delivered[0]` has no `by`",
            ),
            (
                "delivered:\n  - path: Null\n    by: acme/hub\n",
                "`delivered[0]` has no `path`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: Null\n",
                "`delivered[0]` has no `by`",
            ),
            (
                "delivered:\n  - path: NULL\n    by: acme/hub\n",
                "`delivered[0]` has no `path`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: NULL\n",
                "`delivered[0]` has no `by`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: \"\"\n",
                "`delivered[0]` has a `by` that is not one line of text",
            ),
            (
                "delivered:\n  - path: \"  \"\n    by: acme/hub\n",
                "`delivered[0]` has a `path` that is not one line of text",
            ),
            (
                "delivered:\n  - path: [a/b.md]\n    by: acme/hub\n",
                "`delivered[0]` has a `path` that is not one line of text",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: acme/hub\n    from: x\n",
                "`delivered[0]` holds `from`",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: acme/hub\n  - path: \"a/*.md\"\n    by: acme/hub\n",
                "`delivered[1]` has `path: a/*.md`, which holds `*`",
            ),
            (
                "delivered:\n  - path: \"a/b?.md\"\n    by: acme/hub\n",
                "never a pattern",
            ),
            (
                "delivered:\n  - path: \"a/{b,c}.md\"\n    by: acme/hub\n",
                "never a pattern",
            ),
            (
                "delivered:\n  - path: /a/b.md\n    by: acme/hub\n",
                "not the path of one file",
            ),
            (
                "delivered:\n  - path: 'a\\b.md'\n    by: acme/hub\n",
                "not the path of one file",
            ),
            (
                "delivered:\n  - path: a/b/\n    by: acme/hub\n",
                "not the path of one file",
            ),
            (
                "delivered:\n  - path: a/b.md\n    by: acme/hub\n  - path: a/b.md\n    by: acme/other\n",
                "`delivered[1]` names `a/b.md`, which an earlier entry names with `by: acme/hub`",
            ),
        ];
        for (source, words) in forms {
            let refused = read(source).expect_err(source);
            assert!(refused.contains(words), "{source}: {refused}");
        }
    }
}
