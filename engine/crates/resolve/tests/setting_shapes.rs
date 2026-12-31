// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.digest`, `taxonomy.overlay`, `taxonomy.bundles` and
//! `corpus.exclude` of the consumer declaration: the shapes that
//! `package::consumer` takes, and the shapes it refuses (#2730,
//! #2756).
//!
//! What each verb does with a refusal is held over the binary, by
//! `declared_namespace.rs` in the CLI crate.

use headwater_resolve::declared_overlay::Overlay;
use headwater_resolve::package::{self, Consumer};
use headwater_resolve::render_errors;
use std::path::PathBuf;

/// A scratch tree that a failed assertion does not leave behind (#2164),
/// keyed on the case, because cargo runs the cases as threads of one process.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Scratch {
    fn new(case: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-resolve-setting-shapes-{}-{case}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".headwater")).expect("the tree is made");
        Scratch(at)
    }

    /// Read a declaration with `taxonomy` and `corpus` as the last lines of
    /// the block each is named for.
    fn read(&self, taxonomy: &str, corpus: &str) -> Result<Consumer, String> {
        std::fs::write(
            self.0.join(package::CONSUMER),
            format!(
                "taxonomy:\n  package: acme/x\n  version: 1.0.0\n{taxonomy}corpus:\n  root: \
                 docs\n{corpus}"
            ),
        )
        .expect("the declaration writes");
        package::consumer(&self.0).map_err(|errors| render_errors(&errors))
    }

    /// The refusal of a declaration whose `corpus.root` is `root`.
    fn read_root(&self, root: &str) -> String {
        std::fs::write(
            self.0.join(package::CONSUMER),
            format!("taxonomy:\n  package: acme/x\n  version: 1.0.0\ncorpus:\n  root: {root}\n"),
        )
        .expect("the declaration writes");
        match package::consumer(&self.0) {
            Ok(_) => panic!("{root} was read"),
            Err(errors) => render_errors(&errors),
        }
    }
}

#[test]
fn each_setting_of_its_own_shape_is_read_as_written() {
    let tree = Scratch::new("read");
    let consumer = tree
        .read(
            "  digest: sha256:00\n  overlay: .headwater/overlay.yml\n  bundles: [one, two]\n",
            "  exclude:\n    - {path: docs/old/**, reason: An archive.}\n",
        )
        .expect("it reads");
    assert_eq!(consumer.digest.as_deref(), Some("sha256:00"));
    assert_eq!(
        consumer.overlay,
        Some(Overlay::File(".headwater/overlay.yml".to_string()))
    );
    assert_eq!(consumer.bundles, ["one", "two"]);
    assert_eq!(
        consumer.exclusions,
        [("docs/old/**".to_string(), "An archive.".to_string())]
    );

    for (taxonomy, corpus) in [("", ""), ("  bundles: []\n", "  exclude: []\n")] {
        let consumer = tree.read(taxonomy, corpus).expect("it reads");
        assert_eq!(consumer.digest, None);
        assert_eq!(consumer.overlay, None);
        assert!(consumer.bundles.is_empty());
        assert!(consumer.exclusions.is_empty());
    }
}

/// Each refusal names the key, says what it takes and why the value does not
/// fit, and none repeats the value.
#[test]
fn a_setting_of_another_shape_is_refused_by_key_and_never_repeated() {
    let tree = Scratch::new("refused");
    let digest = "`taxonomy.digest` takes one `sha256:` digest";
    let overlay = "`taxonomy.overlay` takes the path of one overlay file, as in `overlay: \
                   .headwater/overlay.yml`, or a mapping of overlay operations";
    let bundles = "`taxonomy.bundles` takes a list of bundle names";
    let exclude = "`corpus.exclude` takes a list of exclusions";
    let nested = "this value is a list or a mapping";
    let item = "this list holds an item that is a list or a mapping";
    let other = "this value is not a list. Write the list, or remove the line";
    let bare = "this value is missing. Write the list, or remove the line";
    for (key, value, is, why) in [
        ("digest", "[SECRET]", digest, nested),
        ("digest", "[]", digest, nested),
        ("digest", "{sha256: SECRET}", digest, nested),
        ("overlay", "[SECRET]", overlay, "this value is a list."),
        ("overlay", "[]", overlay, "this value is a list."),
        ("bundles", "SECRET", bundles, other),
        ("bundles", "\"\"", bundles, other),
        ("bundles", "{SECRET: true}", bundles, other),
        ("bundles", "{}", bundles, other),
        ("bundles", "", bundles, bare),
        ("bundles", "~", bundles, bare),
        ("bundles", "null", bundles, bare),
        ("bundles", "[one, {name: SECRET}]", bundles, item),
        ("bundles", "[one, [SECRET]]", bundles, item),
        ("exclude", "SECRET/**", exclude, other),
        ("exclude", "{path: SECRET, reason: x}", exclude, other),
        ("exclude", "{}", exclude, other),
        ("exclude", "", exclude, bare),
    ] {
        let line = format!("  {key}: {value}\n");
        let (taxonomy, corpus) = match key {
            "exclude" => ("", line.as_str()),
            _ => (line.as_str(), ""),
        };
        let Err(message) = tree.read(taxonomy, corpus) else {
            panic!("`{key}: {value}` was read")
        };
        assert!(
            message.contains(is) && message.contains(why),
            "`{key}: {value}` wants `{is}` and `{why}`: {message}"
        );
        assert!(!message.contains("SECRET"), "`{key}: {value}`: {message}");
        assert!(!message.contains('~'), "`{key}: {value}`: {message}");
    }
}

/// Neither half of an exclusion is blank (#2756). The refusal names the entry
/// by its position, a blank value gets the message of the absent key, and no
/// message repeats a value.
#[test]
fn an_exclusion_with_no_path_or_no_reason_is_refused_by_its_position() {
    let tree = Scratch::new("exclusion-blank");
    let entries = |second: &str| {
        format!("  exclude:\n    - {{path: docs/old/**, reason: An archive.}}\n    - {second}\n")
    };
    for (key, other, is) in [
        ("path", "reason", "an exclusion names a path"),
        ("reason", "path", "an exclusion states a reason"),
    ] {
        let Err(absent) = tree.read("", &entries(&format!("{other}: SECRET"))) else {
            panic!("an entry with no `{key}` was read")
        };
        let at = format!("`corpus.exclude[1]`: {is}, and its `{key}` is missing");
        assert!(absent.contains(&at), "no `{key}` wants `{at}`: {absent}");
        for value in [
            "",
            "~",
            "null",
            "Null",
            "NULL",
            "\"\"",
            "''",
            "\"  \"",
            "\"\\t\\n\"",
            "\"\\u00a0\"",
            ">-",
            "[SECRET]",
            "[]",
            "{SECRET: x}",
        ] {
            // The key under test is last, so that `>-` holds no text.
            let entry = format!("{other}: SECRET\n      {key}: {value}");
            match tree.read("", &entries(&entry)) {
                Ok(_) => panic!("`{key}: {value}` was read"),
                Err(message) => assert_eq!(message, absent, "`{key}: {value}`"),
            }
        }
        assert!(!absent.contains("SECRET"), "{absent}");
        assert!(!absent.contains('~'), "{absent}");
    }

    for second in ["SECRET", "[SECRET]", ""] {
        let Err(message) = tree.read("", &entries(second)) else {
            panic!("the entry `{second}` was read")
        };
        assert!(
            message.contains("`corpus.exclude[1]`: an exclusion is a mapping"),
            "`{second}`: {message}"
        );
        assert!(!message.contains("SECRET"), "`{second}`: {message}");
    }
}

/// A null spelling in quotes is text, and a value is kept as it is written,
/// with the spaces at its ends.
#[test]
fn an_exclusion_keeps_a_quoted_null_and_its_spaces_as_text() {
    let tree = Scratch::new("exclusion-text");
    for text in ["~", "null", "Null", "NULL", " An archive. "] {
        for (path, reason) in [(text, "An archive."), ("docs/old/**", text)] {
            let consumer = tree
                .read(
                    "",
                    &format!("  exclude:\n    - {{path: \"{path}\", reason: \"{reason}\"}}\n"),
                )
                .expect("it reads");
            assert_eq!(
                consumer.exclusions,
                [(path.to_string(), reason.to_string())]
            );
        }
    }
}

/// A mapping under `overlay` is the operations themselves. The value keeps its
/// place in the declaration, and the shape of what it holds is the
/// meta-schema's to judge.
#[test]
fn a_mapping_under_overlay_is_read_as_the_operations() {
    let tree = Scratch::new("block");
    for (value, keys) in [
        ("{}\n", &[][..]),
        ("{add: {}, namespace: A}\n", &["add", "namespace"][..]),
        ("\n    add: {}\n", &["add"][..]),
    ] {
        let consumer = tree
            .read(&format!("  overlay: {value}"), "")
            .expect("it reads");
        let Some(Overlay::Block(block)) = consumer.overlay else {
            panic!("`{value}` is a block")
        };
        let found: Vec<_> = block
            .value
            .as_map()
            .expect("a mapping")
            .iter()
            .map(|entry| entry.key.value.as_str())
            .collect();
        assert_eq!(found, keys);
        assert!(block.span.start.line >= 4, "{:?}", block.span);
    }
}

/// No refusal of the declaration prints a control character of a value raw: it
/// prints the visible text (HW-DR-0132, #2699).
#[test]
fn a_refusal_prints_a_control_character_as_visible_text() {
    let tree = Scratch::new("control");
    let refused = |label: &str, taxonomy: &str, corpus: &str, visible: &str| {
        let Err(message) = tree.read(taxonomy, corpus) else {
            panic!("{label} was read")
        };
        assert!(message.contains(visible), "{label}: {message}");
        assert!(
            !message.chars().any(|one| one != '\n' && one.is_control()),
            "{label}: {message:?}"
        );
        message
    };
    let said = tree.read_root("\"/a\\e\"");
    assert!(
        said.contains("`/a\\x1b`") && !said.contains('\u{1b}'),
        "{said:?}"
    );
    for (label, top) in [
        (
            "a `delivered` pattern",
            "delivered:\n  - {path: \"a\\e*\", by: acme/hub}\n",
        ),
        (
            "a `delivered` key",
            "delivered:\n  - {path: a, by: acme/hub, \"a\\e\": b}\n",
        ),
        (
            "two `delivered` entries",
            "delivered:\n  - {path: \"a\\e\", by: acme/hub}\n  - {path: \"a\\e\", by: acme/hub}\n",
        ),
        ("a `descriptor` key", "descriptor: {\"a\\e\": true}\n"),
        (
            "a repeated `descriptor` key",
            "descriptor: {\"a\\e\": 1, \"a\\e\": 2}\n",
        ),
        ("a quoted `engine`", "engine: \"a\\e\"\n"),
    ] {
        refused(label, "", top, "a\\x1b");
    }
    refused("a bare `engine`", "", "engine: >=0.5\u{9b}\n", ">=0.5\\x9b");

    // Each error of the loader keeps a line of its own.
    let two = refused(
        "two repeated keys",
        "",
        "descriptor: {\"a\\e\": 1, \"a\\e\": 2, b: 1, b: 2}\n",
        "a\\x1b",
    );
    assert!(!two.contains("\\n"), "{two}");
}
