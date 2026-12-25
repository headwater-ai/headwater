// SPDX-License-Identifier: Apache-2.0
//! The operations of an adopter overlay, written as a block of
//! `.headwater/taxonomy.yml` in place of a file of their own (#2731).
//!
//! # The two failures this file exists for
//!
//! The block has to mean what the file means, so the lock of the two forms
//! holds one taxonomy. And the block has to be held to the lock on its own. A
//! digest over the whole declaration would make the lock stale on each edit of
//! an exclusion or of an adopter's own key, which HW-DR-0185 refuses. A block
//! that no digest covers would let `check --strict` pass over a taxonomy that
//! nobody resolved. The first two cases are that pair.
//!
//! `migration.rs` holds `taxonomy migrate --apply` over a block.

use crate::declared_namespace::{Corpus, DECLARATION, LOCK, OVERLAY, STANDARD};

/// All five operations. The last value is a block scalar, because the end of
/// the last value is where a digest over the wrong bytes shows first.
const OPERATIONS: &str = "\
add:
  # An owner is a name here.
  facets.owning_team: {type: string}
remove: [relations.constrains]
remove_from:
  kinds.decision.sections.require: [Consequences]
add_to:
  kinds.decision.sections.require: [Alternatives]
override:
  shelves.decisions.path: \"docs/adr/**\"
  kinds.decision.write_when: |
    a choice between alternatives was made
    and a later reader would question it
";

/// What each of [`OPERATIONS`] leaves in the lock, and what it takes out.
const PRESENT: [&str; 5] = [
    "owning_team:",
    "docs/adr/**",
    "- Alternatives",
    "a later reader would question it",
    "conflicts_with:",
];
const ABSENT: [&str; 3] = ["constrains:", "docs/decisions/**", "- Consequences"];

/// `operations` as the value of `overlay:`, each line four spaces in.
fn block(operations: &str) -> String {
    let mut out = "  overlay:\n".to_string();
    for line in operations.lines() {
        out.push_str(&format!("    {line}\n"));
    }
    out
}

fn path() -> String {
    format!("  overlay: {OVERLAY}\n")
}

/// A corpus of one page over `headwater/standard`, whose declaration holds
/// `overlay` with a sibling key after it, an exclusion and an adopter's key.
fn corpus(label: &str, overlay: &str) -> Corpus {
    let corpus = Corpus::new(&format!("block-{label}"), Some("ACME"), None);
    let bare = corpus.read(DECLARATION);
    let text = bare.replacen(
        "corpus:\n",
        &format!("{overlay}  location: https://acme.example/one.zip\ncorpus:\n"),
        1,
    );
    assert_ne!(text, bare);
    corpus.write(
        DECLARATION,
        &format!(
            "{text}  exclude:\n    - {{path: docs/old/**, reason: An archive.}}\nx-acme:\n  \
             owner: platform\n"
        ),
    );
    corpus
}

/// One edit of the declaration, with `from` there exactly once.
fn edit(corpus: &Corpus, from: &str, to: &str) {
    let text = corpus.read(DECLARATION);
    assert_eq!(text.matches(from).count(), 1, "`{from}` is there once");
    corpus.write(DECLARATION, &text.replacen(from, to, 1));
}

/// The `taxonomy.lock.stale` errors of a strict run, as `(path, message)`.
fn stale(corpus: &Corpus) -> Vec<(String, String)> {
    let ran = corpus.run(&["check", "--strict", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
    let findings = report
        .value
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|node| node.value.as_seq())
        .expect("the report lists findings");
    let field = |finding: &headwater_yaml::Mapping, key: &str| {
        finding
            .get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_default()
    };
    let found: Vec<_> = findings
        .iter()
        .filter_map(|node| node.value.as_map())
        .filter(|finding| field(finding, "rule") == "taxonomy.lock.stale")
        .map(|finding| {
            assert_eq!(field(finding, "severity"), "error");
            (field(finding, "path"), field(finding, "message"))
        })
        .collect();
    let code = i32::from(!found.is_empty());
    assert_eq!(ran.code, Some(code), "{found:?} {}", ran.out);
    found
}

/// The one stale-lock error of a strict run, which is on the declaration.
fn one_stale(corpus: &Corpus, why: &str) -> String {
    let found = stale(corpus);
    assert_eq!(found.len(), 1, "{why}: {found:?}");
    assert_eq!(found[0].0, DECLARATION, "{why}: {found:?}");
    found[0].1.clone()
}

/// The lines of a lock from its `digest:` on, and the paths of its sources.
fn halves(lock: &str) -> (&str, Vec<&str>) {
    let at = lock.find("\n  digest: ").expect("the lock has a digest");
    let sources = lock[..at]
        .lines()
        .filter_map(|line| line.split_once("path: "))
        .map(|(_, rest)| rest.split(',').next().expect("a path").trim_matches('"'))
        .collect();
    (&lock[at..], sources)
}

/// **The decisive case.** The two forms of one overlay give one taxonomy, byte
/// for byte, and the operations took effect in both.
#[test]
fn a_block_and_a_file_of_the_same_operations_give_one_taxonomy() {
    let file = corpus("same-file", &path());
    file.write(OVERLAY, OPERATIONS);
    file.passes(&["taxonomy", "resolve"]);
    let block = corpus("same-block", &block(OPERATIONS));
    assert!(!block.0.join(OVERLAY).exists());
    block.passes(&["taxonomy", "resolve"]);

    let (file, block) = (file.read(LOCK), block.read(LOCK));
    let (from_file, file_sources) = halves(&file);
    let (from_block, block_sources) = halves(&block);
    assert_eq!(
        from_file, from_block,
        "the digest and the resolved taxonomy"
    );
    let package = format!("{STANDARD}/taxonomy.yml");
    assert_eq!(file_sources, [package.as_str(), OVERLAY]);
    assert_eq!(block_sources, [package.as_str(), DECLARATION]);
    for present in PRESENT {
        assert!(from_block.contains(present), "{present}");
    }
    for absent in ABSENT {
        assert!(!from_block.contains(absent), "{absent}");
    }
}

/// An edit in the block that nobody resolved is one error on the declaration,
/// until `resolve` runs. An edit of the declaration outside it is silent.
#[test]
fn an_edit_in_the_block_is_a_stale_lock_and_an_edit_beside_it_is_not() {
    let corpus = corpus("edits", &block(OPERATIONS));
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);

    for (from, to) in [
        // The first value, one in the middle, and the last one of the block.
        ("{type: string}", "{type: integer}"),
        ("docs/adr/**", "docs/ruled/**"),
        ("would question it", "would doubt it"),
    ] {
        edit(&corpus, from, to);
        let message = one_stale(&corpus, from);
        assert!(
            message.contains("the `overlay` block of `.headwater/taxonomy.yml` hashes to"),
            "{message}"
        );
        let checked = corpus.run(&["taxonomy", "resolve", "--check"]);
        assert_eq!(checked.code, Some(1), "{}", checked.err);
        assert!(
            checked
                .err
                .contains("  .headwater/taxonomy.yml has changed since the lock was written"),
            "{}",
            checked.err
        );
        corpus.passes(&["taxonomy", "resolve"]);
        assert!(stale(&corpus).is_empty(), "a resolve clears it: {from}");
    }

    let lock = corpus.read(LOCK);
    for (from, to) in [
        ("An archive.", "A closed archive."),
        ("owner: platform", "owner: docs-team"),
        (
            "https://acme.example/one.zip",
            "https://acme.example/two.zip",
        ),
        ("taxonomy:\n", "# A note of this team.\n\ntaxonomy:\n"),
    ] {
        edit(&corpus, from, to);
        assert!(stale(&corpus).is_empty(), "{from}: {:?}", stale(&corpus));
        corpus.passes(&["taxonomy", "resolve", "--check"]);
        corpus.passes(&["taxonomy", "resolve"]);
        assert_eq!(corpus.read(LOCK), lock, "the lock keeps its bytes: {from}");
    }
}
