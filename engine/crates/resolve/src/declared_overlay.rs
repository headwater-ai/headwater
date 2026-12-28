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
//!
//! # A message names the place that the declaration states
//!
//! A message that tells its reader to edit the overlay takes the place from
//! [`Place`], and writes no path by hand (#2759). A path written by hand is
//! wrong where the overlay is a block or is at another path, and a reader who
//! follows it makes a file that nothing reads. [`Unread`] is the report of
//! such a file.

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

/// The path that `headwater init` gives the overlay file.
pub const DEFAULT: &str = ".headwater/overlay.yml";

/// Where a reader edits the overlay, as a message names it.
///
/// The [`Display`](std::fmt::Display) form completes "under `add:` in …".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// The file at this path, as the declaration writes it.
    File(String),
    /// The block that the declaration holds.
    Block,
    /// No place yet, because the declaration has no `overlay` key. A message
    /// names the block to write, because a file alone is read by nothing.
    #[default]
    Unwritten,
}

impl Place {
    pub fn of(overlay: Option<&Overlay>) -> Place {
        match overlay {
            Some(Overlay::File(path)) => Place::File(path.clone()),
            Some(Overlay::Block(_)) => Place::Block,
            None => Place::Unwritten,
        }
    }

    /// The place with a path in backticks, for a text that writes each path so.
    pub fn quoted(&self) -> String {
        match self {
            Place::File(_) => format!("`{self}`"),
            Place::Block | Place::Unwritten => self.to_string(),
        }
    }

    /// `line`, which is indented for a file whose `add:` is at column 0, as a
    /// reader pastes it at this place. The `add:` of a block is four columns
    /// in: `taxonomy:`, then `overlay:`, then `add:`.
    pub fn pasted(&self, line: &str) -> String {
        match self {
            Place::Block | Place::Unwritten if !line.is_empty() => format!("    {line}"),
            _ => line.to_string(),
        }
    }
}

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The path is text of the adopter, so it is printed as visible
            // text (#1970).
            Place::File(path) => f.write_str(&headwater_paint::visible(path)),
            Place::Block => write!(f, "the `overlay` block of `{CONSUMER}`"),
            Place::Unwritten => write!(
                f,
                "an `overlay:` block that you write below `taxonomy:` in `{CONSUMER}`"
            ),
        }
    }
}

/// A file at [`DEFAULT`] that the declaration does not name, so nothing reads
/// it (#2759).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// What the declaration states in place of that file.
    pub place: Place,
    /// The digest of the bytes of the file, where it reads.
    pub digest: Option<String>,
}

impl Unread {
    /// The reading for one tree, and `None` where no file is at [`DEFAULT`] or
    /// where the declaration names it.
    ///
    /// It compares files and not text, so `./.headwater/overlay.yml` and a
    /// symbolic link between the two paths name one file.
    pub fn read(root: &Path, overlay: Option<&Overlay>) -> Option<Unread> {
        let at = root.join(DEFAULT);
        if !std::fs::metadata(&at).ok()?.is_file() {
            return None;
        }
        if let Some(Overlay::File(path)) = overlay {
            // The default file is there, so a declared file that is gone gives
            // `None` against a path.
            let real = |path: &Path| std::fs::canonicalize(path).ok();
            if real(&root.join(path)) == real(&at) {
                return None;
            }
        }
        Some(Unread {
            place: Place::of(overlay),
            digest: std::fs::read(&at)
                .ok()
                .map(|bytes| headwater_hash::digest(&bytes)),
        })
    }

    /// Why nothing reads the file.
    pub fn why(&self) -> String {
        match &self.place {
            Place::File(path) => format!(
                "`taxonomy.overlay` in `{CONSUMER}` names `{path}`, so nothing reads this file"
            ),
            Place::Block => format!(
                "`taxonomy.overlay` in `{CONSUMER}` holds the overlay as a block, so nothing \
                 reads this file"
            ),
            Place::Unwritten => {
                format!("`{CONSUMER}` has no `taxonomy.overlay` key, so nothing reads this file")
            }
        }
    }

    /// What a reader does about it.
    pub fn remedy(&self) -> String {
        match &self.place {
            Place::File(path) => {
                format!("move what you want to keep into `{path}`, then delete this file")
            }
            Place::Block => {
                "move what you want to keep into the block, then delete this file".to_string()
            }
            Place::Unwritten => format!(
                "write `overlay: {DEFAULT}` below `taxonomy:` in `{CONSUMER}` to use this file, \
                 or delete it"
            ),
        }
    }

    /// The report on one line, for a verb that prints no finding.
    pub fn line(&self) -> String {
        let said = format!(
            "{DEFAULT}: {}. To correct it, {}",
            self.why(),
            self.remedy()
        );
        headwater_paint::visible(&said).into_owned()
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

    fn named(path: &str) -> Overlay {
        Overlay::File(path.to_string())
    }

    fn inline() -> Overlay {
        Overlay::Block(headwater_yaml::load("add: {}\n").expect("it loads"))
    }

    /// Each form of the declaration has one place, as a message prints it with
    /// a path in backticks and without, and one form of a pasted line.
    #[test]
    fn a_message_names_the_place_that_the_declaration_states() {
        let block = "the `overlay` block of `.headwater/taxonomy.yml`";
        let unwritten =
            "an `overlay:` block that you write below `taxonomy:` in `.headwater/taxonomy.yml`";
        for (overlay, bare, quoted, pasted) in [
            (
                Some(named(DEFAULT)),
                DEFAULT,
                "`.headwater/overlay.yml`",
                "  a: b",
            ),
            (
                Some(named("a\tb.yml")),
                "a\\tb.yml",
                "`a\\tb.yml`",
                "  a: b",
            ),
            (Some(inline()), block, block, "      a: b"),
            (None, unwritten, unwritten, "      a: b"),
        ] {
            let place = Place::of(overlay.as_ref());
            assert_eq!(place.to_string(), bare);
            assert_eq!(place.quoted(), quoted);
            assert_eq!(place.pasted("  a: b"), pasted);
            assert_eq!(place.pasted(""), "", "an empty line stays empty");
        }
    }

    /// A scratch tree that goes when the case ends, a failed one included.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The reading over one tree of this case's own, in each form, with the
    /// default file absent, present, and a directory.
    #[test]
    fn a_default_file_that_the_declaration_does_not_name_is_unread() {
        let scratch = Scratch(std::env::temp_dir().join(format!(
            "headwater-resolve-unread-overlay-{}",
            std::process::id()
        )));
        let root = scratch.0.clone();
        std::fs::create_dir_all(root.join(".headwater")).expect("the tree is made");
        std::fs::write(root.join("ours.yml"), "add: {}\n").expect("a file");
        let read = |overlay: Option<Overlay>| Unread::read(&root, overlay.as_ref());
        assert_eq!(read(None), None, "no file is there");

        let at = root.join(DEFAULT);
        std::fs::write(&at, "add: {}\n").expect("a file");
        assert_eq!(read(Some(named(DEFAULT))), None);
        assert_eq!(
            read(Some(named("./.headwater/../.headwater/overlay.yml"))),
            None
        );
        for (overlay, why, remedy) in [
            (
                Some(inline()),
                "`taxonomy.overlay` in `.headwater/taxonomy.yml` holds the overlay as a block",
                "move what you want to keep into the block, then delete this file",
            ),
            (
                Some(named("ours.yml")),
                "`taxonomy.overlay` in `.headwater/taxonomy.yml` names `ours.yml`",
                "move what you want to keep into `ours.yml`, then delete this file",
            ),
            (
                // A declared file that is gone names another file too.
                Some(named("gone.yml")),
                "`taxonomy.overlay` in `.headwater/taxonomy.yml` names `gone.yml`",
                "move what you want to keep into `gone.yml`, then delete this file",
            ),
            (
                None,
                "`.headwater/taxonomy.yml` has no `taxonomy.overlay` key",
                "write `overlay: .headwater/overlay.yml` below `taxonomy:` in \
                 `.headwater/taxonomy.yml` to use this file, or delete it",
            ),
        ] {
            let unread = read(overlay).expect("nothing reads the file");
            assert_eq!(unread.digest, Some(headwater_hash::digest(b"add: {}\n")));
            let why = format!("{why}, so nothing reads this file");
            assert_eq!(unread.why(), why);
            assert_eq!(unread.remedy(), remedy);
            assert_eq!(
                unread.line(),
                format!("{DEFAULT}: {why}. To correct it, {remedy}")
            );
        }

        std::fs::remove_file(&at).expect("the file goes");
        std::fs::create_dir(&at).expect("a directory");
        assert_eq!(read(None), None, "a directory is no overlay file");
    }
}
