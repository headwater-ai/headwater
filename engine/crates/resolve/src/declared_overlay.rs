// SPDX-License-Identifier: Apache-2.0
//! The overlay a consumer declares: the path of a file, or the operations
//! themselves as a block of the declaration.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#consuming)
//! gives both forms, and
//! [HW-DR-0193](../../../../docs/decisions/0193-an-adopter-writes-its-overlay-as-a-block-of-the-declaration-and-the-lock-holds-a-digest-of-the-block-alone.md)
//! rules on the second one. Both are values of one key, so a declaration
//! cannot state the two of them.
//!
//! # The block is a source of the lock, and the declaration is not
//!
//! The lock records a digest of each source, so that an edit nobody resolved
//! is found without resolving. A digest of the whole declaration would report
//! an edit of an exclusion or of an adopter's own `x-` key, which HW-DR-0185
//! refuses. So the lock lists the block under the path of the declaration, and
//! its digest is over [`canonical`], the text of the block alone. Every reader
//! that holds a recorded digest to the tree reads the bytes through
//! [`source_bytes`], because the path alone names more than the block.

use crate::error::ResolveError;
use crate::package::CONSUMER;
use crate::source::{Role, Source};
use headwater_yaml::{Spanned, Value};
use std::path::Path;

/// What the `overlay` key of the `taxonomy:` block holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// The path of the overlay file, as the declaration writes it.
    File(String),
    /// The mapping itself. Its spans are positions in the declaration, so a
    /// message about an operation names the line a reader opens.
    Block(Spanned<Value>),
}

impl Overlay {
    /// The file the operations are written in, as a reader of the repository
    /// would write it.
    pub fn at(&self) -> &str {
        match self {
            Overlay::File(path) => path,
            Overlay::Block(_) => CONSUMER,
        }
    }

    /// The operations as a source, with no permission of an adopter yet.
    pub fn source(&self, root: &Path) -> Result<Source, Vec<ResolveError>> {
        match self {
            Overlay::File(path) => Source::read(&root.join(path), path, Role::Overlay),
            Overlay::Block(block) => Ok(Source {
                name: CONSUMER.to_string(),
                role: Role::Overlay,
                root: block.clone(),
                text: canonical(&block.value),
                selected_as: None,
                adopter: false,
                hub: false,
            }),
        }
    }
}

/// The `taxonomy.overlay` mapping of a loaded declaration, where it holds one.
pub fn block(declaration: &Value) -> Option<&Spanned<Value>> {
    let taxonomy = declaration.as_map()?.get("taxonomy")?.value.as_map()?;
    taxonomy
        .get("overlay")
        .filter(|node| node.value.as_map().is_some())
}

/// The bytes that the digest of one lock source is over, or `None` where the
/// source is not there.
///
/// For the path of the declaration they are the [`canonical`] text of its
/// `overlay` block, and for every other path the bytes of the file. The path
/// names the block and never the whole file, because the declaration cannot be
/// an overlay file: its `corpus` key is no operation. A named pipe or a device
/// is never opened (#1366).
pub fn source_bytes(root: &Path, path: &str) -> Option<Vec<u8>> {
    let at = root.join(path);
    if !std::fs::metadata(&at).ok()?.is_file() {
        return None;
    }
    if path != CONSUMER {
        return std::fs::read(&at).ok();
    }
    let declaration = crate::source::load(&at).ok()?;
    block(&declaration.value).map(|node| canonical(&node.value).into_bytes())
}

/// One value as text that is equal for two values only where they are the same
/// value, and that holds nothing else.
///
/// A slice of the file would end where the parser puts the end of a block,
/// which moves with the comment or the key that follows it. This text depends
/// on no position, comment, indentation or line ending. It keeps whether a
/// scalar is plain, because `null` and `"null"` are two values. The lock holds
/// a digest of it, so a change here makes each lock of a block stale.
fn canonical(value: &Value) -> String {
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

fn write(value: &Value, depth: usize, out: &mut String) {
    use crate::render::quoted;
    let pad = " ".repeat(depth);
    match value {
        Value::Scalar(scalar) => {
            let kind = if scalar.is_plain() { "plain" } else { "text" };
            out.push_str(&format!("{pad}{kind} {}\n", quoted(&scalar.text)));
        }
        Value::Seq(items) => {
            out.push_str(&format!("{pad}list\n"));
            for item in items {
                write(&item.value, depth + 1, out);
            }
        }
        Value::Map(map) => {
            out.push_str(&format!("{pad}map\n"));
            for entry in map {
                out.push_str(&format!("{pad} key {}\n", quoted(&entry.key.value)));
                write(&entry.value.value, depth + 2, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(source: &str) -> String {
        canonical(&headwater_yaml::load(source).expect("it loads").value)
    }

    /// The lock holds a digest of this text, so its form is recorded here.
    #[test]
    fn the_canonical_text_has_one_form() {
        assert_eq!(
            text("add:\n  a.b: {c: [1, \"x\"], d: {}}\nremove: []\n"),
            "map\n key \"add\"\n  map\n   key \"a.b\"\n    map\n     key \"c\"\n      list\n       \
             plain \"1\"\n       text \"x\"\n     key \"d\"\n      map\n key \"remove\"\n  list\n"
        );
    }

    #[test]
    fn two_values_have_two_texts_and_one_value_has_one() {
        let different = [
            "a: [b, c]",
            "a: [\"b, c\"]",
            "a: b",
            "a: [b]",
            "a: {b: c}",
            "a: null",
            "a: \"null\"",
            "a: [[b], c]",
            "a: [[b, c]]",
            "a: []",
            "a: {}",
            "a: |\n  x\n",
            "a: |-\n  x\n",
            "a: |+\n  x\n\n",
            "{a: b, c: d}",
            "{c: d, a: b}",
        ];
        for (at, left) in different.iter().enumerate() {
            for right in &different[at + 1..] {
                assert_ne!(text(left), text(right), "{left} and {right}");
            }
        }
        let one = text("a:\n  b: |\n    x\n    y\n  c: [d]\n");
        for same in [
            "# A comment.\na:\n    b: |\n        x\n        y\n    # Another.\n    c:\n    - d\n\n",
            "a:\r\n  b: |\r\n    x\r\n    y\r\n  c: [d]\r\n",
            "{a: {b: \"x\\ny\\n\", c: [d]}}",
        ] {
            assert_eq!(text(same), one, "{same:?}");
        }
    }
}
