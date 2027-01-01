// SPDX-License-Identifier: Apache-2.0
//! A key of the consumer declaration that this engine does not read (#2550).
//!
//! Each reader of the declaration takes the keys it knows and never looks at
//! the others. So `overlays:` in place of `overlay:` resolved a lock without
//! the overlay, and no message named the key. This is the report of such a key.
//! It changes no verdict: a later engine can read the key, and a repository
//! that moves between two engines keeps both working.
//!
//! **Three places and no deeper.** The top level, `taxonomy` and `corpus`. A
//! key inside an overlay block, a site, an exclusion or an import belongs to
//! the reader of that block.
//!
//! **A new key of the declaration is added here in the same change.** A key
//! that a reader takes and this list does not hold is reported as unread, and
//! that report is false.

use crate::package::{BUNDLES, CONSUMER, ENGINE, ENGINE_LABEL};
use crate::release;
use headwater_yaml::Mapping;
use std::path::Path;

/// What the top-level key of an adopter starts with (HW-DR-0185). The engine
/// never reports one. The promise is for the top level and for lower case.
const ADOPTER: &str = "x-";

/// Every top-level key that the engine reads. The last five have their readers
/// in crates that build on this one.
const TOP: [&str; 12] = [
    "taxonomy",
    "corpus",
    ENGINE,
    ENGINE_LABEL,
    crate::descriptor::DESCRIPTOR,
    crate::delivered::DELIVERED,
    crate::tool::KEY,
    "imports",
    "harvests",
    "conformance",
    "harness_policy",
    "engine_source",
];

/// Every key that the engine reads directly under `taxonomy`.
const TAXONOMY: [&str; 6] = [
    "package", "version", "digest", "location", BUNDLES, "overlay",
];

/// Every key that the engine reads directly under `corpus`.
const CORPUS: [&str; 5] = ["root", "roots", crate::namespace::KEY, "sites", "exclude"];

/// One key that the engine does not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadKey {
    /// The block that holds the key, or `None` for the top level.
    pub block: Option<&'static str>,
    /// The key as the declaration states it.
    pub key: String,
}

/// Every such key of the declaration of one tree: the keys of `taxonomy`, then
/// those of `corpus`, then the top level, each in the order of the file.
///
/// A declaration that is absent, does not load or is no mapping gives none,
/// because the verb that reads it refuses it for that reason.
pub fn read(root: &Path) -> Vec<UnreadKey> {
    let Ok(loaded) = crate::source::load(&root.join(CONSUMER)) else {
        return Vec::new();
    };
    loaded.value.as_map().map(unread).unwrap_or_default()
}

fn unread(declaration: &Mapping) -> Vec<UnreadKey> {
    let inside = |block| declaration.get(block).and_then(|node| node.value.as_map());
    [
        (Some("taxonomy"), inside("taxonomy"), &TAXONOMY[..]),
        (Some("corpus"), inside("corpus"), &CORPUS[..]),
        (None, Some(declaration), &TOP[..]),
    ]
    .into_iter()
    .flat_map(|(block, map, known)| {
        map.into_iter()
            .flat_map(Mapping::entries)
            .map(|entry| &entry.key.value)
            .filter(move |key| !known.contains(&key.as_str()))
            .filter(move |key| block.is_some() || !key.starts_with(ADOPTER))
            .map(move |key| UnreadKey {
                block,
                key: key.clone(),
            })
    })
    .collect()
}

impl UnreadKey {
    /// The report on one line. The key is written escaped, so a control
    /// character in a quoted key cannot break the line. The value is not
    /// repeated, because nothing says what an unknown key holds.
    pub fn line(&self) -> String {
        let (place, key) = match self.block {
            Some(block) => ("key", format!("{block}.{}", self.key)),
            None => ("top-level key", self.key.clone()),
        };
        format!(
            "{CONSUMER} states the {place} {key:?}, and engine {} does not read it",
            release::ENGINE
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{read, unread, UnreadKey};
    use crate::{package::CONSUMER, release::ENGINE};

    fn of(text: &str) -> Vec<UnreadKey> {
        let loaded = headwater_yaml::load(text).expect("the declaration loads");
        unread(loaded.value.as_map().expect("a mapping"))
    }

    /// Every key that a reader of the declaration takes, written out here and
    /// not taken from the lists, so a key that leaves a list fails this case.
    /// `root` and `roots` exclude each other, so the block is read twice.
    #[test]
    fn a_declaration_with_every_key_the_engine_reads_gives_none() {
        for root in ["root: docs", "roots: [docs, notes]"] {
            let text = format!(
                "taxonomy:\n  package: a/b\n  version: 1.0.0\n  digest: sha256:0\n  \
                 location: l\n  bundles: [c]\n  overlay: o.yml\n\
                 corpus:\n  {root}\n  namespace: HW\n  sites: []\n  exclude: []\n\
                 engine: \">=0\"\nengine_label: r1\ndescriptor: {{}}\ndelivered: []\n\
                 imports: {{}}\nharvests: {{}}\nconformance: {{}}\nharness: codex\n\
                 harness_policy: p\nengine_source: s\n"
            );
            assert_eq!(of(&text), []);
        }
    }

    /// A key is known at its own level alone, and no deeper block is read.
    #[test]
    fn a_key_is_known_at_its_own_level_alone() {
        let found = of(
            "taxonomy:\n  root: a\n  overlay: {ad: {}}\ncorpus:\n  package: b\n  \
             sites: [{id: c}]\nexclude: []\nimports: {any: {thing: 1}}\n",
        );
        let found: Vec<_> = found
            .iter()
            .map(|unread| (unread.block, unread.key.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                (Some("taxonomy"), "root"),
                (Some("corpus"), "package"),
                (None, "exclude"),
            ]
        );
    }

    /// A block of the wrong shape has no keys, and its own refusal speaks.
    #[test]
    fn a_block_that_is_no_mapping_gives_none() {
        assert_eq!(of("taxonomy: a\ncorpus: [b]\n"), []);
    }

    /// A scratch tree that goes when the case ends, a failed one too.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The reading of a file and the two forms of the line. A tree with no
    /// declaration, and one that does not load, give none.
    #[test]
    fn a_declaration_on_disk_gives_one_line_for_each_key() {
        let scratch = Scratch(std::env::temp_dir().join(format!(
            "headwater-resolve-unread-key-{}",
            std::process::id()
        )));
        let root = &scratch.0;
        let declaration = root.join(CONSUMER);
        std::fs::create_dir_all(declaration.parent().expect("a parent")).expect("a directory");
        assert_eq!(read(root), []);

        let write = |text: &str| std::fs::write(&declaration, text).expect("the file writes");
        write("corpus: [\n");
        assert_eq!(read(root), []);

        write("corpus:\n  \"si\\net\": hidden\ndeliverd: hidden\n");
        let lines: Vec<_> = read(root).iter().map(UnreadKey::line).collect();
        let said =
            |what| format!("{CONSUMER} states the {what}, and engine {ENGINE} does not read it");
        assert_eq!(
            lines,
            [
                said(r#"key "corpus.si\net""#),
                said(r#"top-level key "deliverd""#),
            ]
        );
    }
}
