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

use crate::common::Root;
use crate::declared_namespace::{Corpus, DECLARATION, LOCK, OVERLAY, STANDARD};
use std::path::Path;

/// All five operations. The last value is a block scalar, because the end of
/// the last value is where a digest over the wrong bytes shows first.
const OPERATIONS: &str = "\
add:
  # A specification has a number of its own here.
  identifier_schemes.specification_id:
    pattern: \"{namespace}-SP-{seq:04d}\"
    allocation: reconcile-first
  kinds.specification.identifier: {scheme: specification_id}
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
    "{namespace}-SP-{seq:04d}",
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
        out.push_str(&match line {
            "" => "\n".to_string(),
            line => format!("    {line}\n"),
        });
    }
    out
}

/// Move the overlay file of a copy of this repository into its declaration.
pub(crate) fn into_a_block(at: &Path) {
    let (file, declaration) = (at.join(OVERLAY), at.join(DECLARATION));
    let operations = std::fs::read_to_string(&file).expect("the overlay reads");
    let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
    assert_eq!(text.matches(&path()).count(), 1, "it names the overlay");
    std::fs::write(&declaration, text.replacen(&path(), &block(&operations), 1))
        .expect("the declaration writes");
    std::fs::remove_file(&file).expect("the overlay goes");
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

/// A lock with its last source, which is the overlay, replaced by one word, and
/// the paths of all its sources.
fn halves(lock: &str) -> (String, Vec<&str>) {
    let paths: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("    - path: "))
        .collect();
    let entry = format!("    - path: {}\n      digest: ", paths.last().expect("one"));
    let (before, rest) = lock.split_once(&entry).expect("the last source");
    let (_, after) = rest.split_once('\n').expect("a digest is one line");
    (format!("{before}OVERLAY\n{after}"), paths)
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
        ("-SP-", "-SPEC-"),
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

/// The overlay of this repository, whole, in either form: its lock keeps its
/// digest and its taxonomy.
#[test]
fn the_overlay_of_this_repository_gives_its_own_lock_as_a_block() {
    let root = Root::new("block-own-overlay");
    let lock = || std::fs::read_to_string(root.at.join(LOCK)).expect("the lock reads");
    let before = lock();
    into_a_block(&root.at);
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let after = lock();
    let ((was, from), (now, to)) = (halves(&before), halves(&after));
    assert!(was == now, "one digest and one taxonomy");
    assert_eq!(from.last(), Some(&OVERLAY));
    assert_eq!(to.last(), Some(&DECLARATION));
    assert_eq!(from[..from.len() - 1], to[..to.len() - 1]);
}

/// A message about an operation names the declaration, and the line and the
/// column of the operation in it: one that the meta-schema refuses, one that
/// the merge refuses, and a key that is no operation.
#[test]
fn a_message_about_an_operation_names_the_declaration_and_its_line() {
    for (label, operation, address, says) in [
        (
            "schema",
            "add: {nosuch.x: 1}",
            "add.nosuch.x",
            "names nothing the meta-schema declares",
        ),
        (
            "merge",
            "remove: [facets.nosuch]",
            "remove.facets.nosuch",
            "is not declared, so there is nothing to remove",
        ),
        ("path", "path: x", "path", "is not an overlay operation"),
    ] {
        let corpus = corpus(
            &format!("message-{label}"),
            &block(&format!("# A note.\n{operation}\n")),
        );
        let text = corpus.read(DECLARATION);
        let line = 1 + text
            .lines()
            .position(|line| line.trim() == operation)
            .expect("the operation is there");
        // Four spaces of indentation, then the key, or the item in its list.
        let column = 5 + operation.find(['{', '[']).map_or(0, |at| at + 1);
        for verb in ["validate", "resolve"] {
            let ran = corpus.run(&["taxonomy", verb]);
            assert_eq!(ran.code, Some(1), "{label}, {verb}: {}", ran.flat());
            let named = format!("{DECLARATION} `{address}` ({line}:{column}): ");
            assert!(
                ran.err.contains(&named) && ran.err.contains(says),
                "{label}, {verb} names {named}: {}",
                ran.err
            );
        }
        assert!(!corpus.0.join(LOCK).exists(), "{label}: no lock is written");
    }
}

/// One key holds either form, so a declaration that states both is refused,
/// and so is a declaration that names itself.
#[test]
fn a_block_beside_a_path_is_refused() {
    let named_inside = "  overlay:\n    path: .headwater/overlay.yml\n    add: {}\n";
    let itself = format!("  overlay: {DECLARATION}\n");
    for (label, overlay, says) in [
        (
            "twice",
            format!("{}{}", path(), block("add: {}")),
            "overlay",
        ),
        (
            "inside",
            named_inside.to_string(),
            "`path` is not an overlay operation; the operations are `add`",
        ),
        ("itself", itself, "`corpus` is not an overlay operation"),
    ] {
        let corpus = corpus(&format!("both-{label}"), &overlay);
        corpus.write(OVERLAY, "add: {}\n");
        let ran = corpus.run(&["taxonomy", "resolve"]);
        assert_eq!(ran.code, Some(1), "{label}: {}", ran.flat());
        assert!(ran.err.contains(DECLARATION), "{label}: {}", ran.err);
        assert!(ran.err.contains(says), "{label}: {}", ran.err);
        assert!(!corpus.0.join(LOCK).exists(), "{label}");
    }
}

/// A block with no operation is an overlay with none, as a file of `{}` is.
#[test]
fn an_empty_block_resolves_as_an_empty_file_does() {
    let file = corpus("empty-file", &path());
    file.write(OVERLAY, "{}\n");
    file.passes(&["taxonomy", "resolve"]);
    let block = corpus("empty-block", "  overlay: {}\n");
    block.passes(&["taxonomy", "resolve"]);
    block.passes(&["check", "--strict"]);
    assert_eq!(halves(&file.read(LOCK)).0, halves(&block.read(LOCK)).0);
}

/// The overlay moves between the two forms, or goes, with no resolve: each is
/// an error on the declaration, and its text is true of the tree.
#[test]
fn a_block_that_appears_or_goes_is_a_stale_lock() {
    let block_of = block(OPERATIONS);
    let gone = "`.headwater/taxonomy.yml` holds no `overlay` block now, and \
                `.headwater/taxonomy.lock` was resolved from one, at sha256:";

    let corpus_of_block = corpus("goes", &block_of);
    corpus_of_block.passes(&["taxonomy", "resolve"]);
    let whole = corpus_of_block.read(DECLARATION);
    edit(&corpus_of_block, &block_of, "");
    let message = one_stale(&corpus_of_block, "the block is deleted");
    assert!(message.contains(gone), "{message}");
    let checked = corpus_of_block.run(&["taxonomy", "resolve", "--check"]);
    assert_eq!(checked.code, Some(1), "{}", checked.err);

    corpus_of_block.write(DECLARATION, &whole);
    assert!(stale(&corpus_of_block).is_empty());
    corpus_of_block.write(OVERLAY, OPERATIONS);
    edit(&corpus_of_block, &block_of, &path());
    let message = one_stale(&corpus_of_block, "a path replaces the block");
    assert!(message.contains(gone), "{message}");

    let selects = "it selects 2 source(s) now, in this order: \
                   `.headwater/packages/headwater-standard/taxonomy.yml`, the `overlay` block of \
                   `.headwater/taxonomy.yml`; and the lock was resolved from 2: \
                   `.headwater/packages/headwater-standard/taxonomy.yml`, \
                   `.headwater/overlay.yml`";
    let corpus = corpus("comes", &path());
    corpus.write(OVERLAY, OPERATIONS);
    corpus.passes(&["taxonomy", "resolve"]);
    edit(&corpus, &path(), &block_of);
    let message = one_stale(&corpus, "a block replaces the path");
    assert!(message.contains(selects), "{message}");

    // The usual next step deletes the file, and the declaration keeps its
    // finding beside the one on the file.
    std::fs::remove_file(corpus.0.join(OVERLAY)).expect("the overlay goes");
    let found = stale(&corpus);
    let on: Vec<&str> = found.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(on, [OVERLAY, DECLARATION], "{found:?}");
    assert!(found[1].1.contains(selects), "{found:?}");
}

/// Every source of the lock is there and the selection resolves to nothing, so
/// no other finding says it, and the one on the declaration does.
#[test]
fn a_selection_that_does_not_resolve_beside_a_block_is_a_stale_lock() {
    let corpus = corpus("unresolved", &block(OPERATIONS));
    corpus.passes(&["taxonomy", "resolve"]);
    edit(&corpus, "  overlay:\n", "  bundles: [absent]\n  overlay:\n");
    let message = one_stale(&corpus, "a bundle that the package does not hold");
    assert!(
        message.contains("the sources it selects do not resolve: ") && message.contains("absent"),
        "{message}"
    );
}

/// The digest is over the operations and not over their spelling, so CRLF line
/// ends, a comment and another place in the file are no edit.
#[test]
fn a_block_that_is_written_another_way_is_not_stale() {
    let corpus = corpus("spelling", &block(OPERATIONS));
    corpus.passes(&["taxonomy", "resolve"]);
    let lock = corpus.read(LOCK);
    let lf = corpus.read(DECLARATION);
    let sibling = "  location: https://acme.example/one.zip\n";
    let before = lf.replacen(sibling, "", 1);
    let last = before.replacen("  overlay:\n", &format!("{sibling}  overlay:\n"), 1);
    let trailing = lf.replacen(sibling, &format!("\n    # The end.\n\n{sibling}"), 1);
    for (label, text) in [
        ("CRLF", lf.replace('\n', "\r\n")),
        ("the block last", last),
        ("a comment after it", trailing),
        ("another indentation", lf.replace("\n    ", "\n      ")),
    ] {
        assert_ne!(text, lf, "{label}");
        corpus.write(DECLARATION, &text);
        assert!(stale(&corpus).is_empty(), "{label}: {:?}", stale(&corpus));
        corpus.passes(&["taxonomy", "resolve", "--check"]);
        corpus.passes(&["taxonomy", "resolve"]);
        assert_eq!(corpus.read(LOCK), lock, "{label}");
    }
}

/// `taxonomy diff` and `headwater conformance` hold the same digest: an edit
/// beside the block moves no source for either, and an edit in it does.
#[test]
fn diff_and_conformance_read_the_block_and_not_the_declaration() {
    let corpus = corpus("readers", &block(OPERATIONS));
    corpus.passes(&["taxonomy", "resolve"]);
    let package = corpus.0.join(STANDARD);
    let package = package.to_str().expect("utf-8");
    let diff = |corpus: &Corpus| corpus.run(&["taxonomy", "diff", package]).flat();
    let conformance = |corpus: &Corpus| corpus.run(&["conformance"]).flat();

    edit(&corpus, "An archive.", "A closed archive.");
    let text = diff(&corpus);
    assert!(text.contains("resolved to the same text"), "{text}");
    assert!(!text.contains("whose sources have moved"), "{text}");
    let text = conformance(&corpus);
    assert!(text.contains("lock.current met"), "{text}");

    edit(&corpus, "docs/adr/**", "docs/ruled/**");
    let text = diff(&corpus);
    assert!(text.contains("moved .headwater/taxonomy.yml"), "{text}");
    let text = conformance(&corpus);
    assert!(
        text.contains("lock.current gap") && text.contains("1 source moved"),
        "{text}"
    );

    // An overlay file keeps what it had: CRLF line ends alone move no source.
    let corpus = self::corpus("readers-file", &path());
    corpus.write(OVERLAY, OPERATIONS);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.write(OVERLAY, &OPERATIONS.replace('\n', "\r\n"));
    let text = diff(&corpus);
    assert!(text.contains("resolved to the same text"), "{text}");
    assert!(!text.contains("whose sources have moved"), "{text}");
    let text = conformance(&corpus);
    assert!(text.contains("lock.current met"), "{text}");
}

/// A gate compares the digest of a file, so the read set holds the declaration
/// under the digest of its own bytes, once.
#[test]
fn the_read_set_holds_the_declaration_and_not_the_block() {
    let corpus = corpus("read-set", &block(OPERATIONS));
    corpus.passes(&["taxonomy", "resolve"]);
    let at = corpus.0.join("clean.readset");
    let at = at.to_str().expect("utf-8");
    corpus.passes(&["check", "--strict", "--read-set", at]);
    let recorded = corpus.read("clean.readset");
    let lines: Vec<&str> = recorded
        .lines()
        .filter(|line| line.contains(DECLARATION))
        .collect();
    let digest = headwater_hash::digest(corpus.read(DECLARATION).as_bytes());
    assert_eq!(lines, [format!("input {DECLARATION} {digest}")]);
}

/// The block holds what the file may hold, so it can state the namespace of
/// the corpus. The setup steps then ask for none, and a second value in
/// `corpus.namespace` is refused with a sentence that names one file.
#[test]
fn a_block_states_the_namespace_as_the_file_does() {
    let corpus = Corpus::new("block-namespace", None, None);
    let bare = corpus.read(DECLARATION);
    let with = |namespace: &str| {
        bare.replacen(
            "corpus:\n",
            &format!("  overlay:\n    namespace: ACME\n    add: {{}}\ncorpus:\n{namespace}"),
            1,
        )
    };
    let asks = "namespace: ACME";
    let steps = corpus.run(&["check"]).flat();
    assert!(steps.contains(asks), "with no namespace: {steps}");
    corpus.write(DECLARATION, &with(""));
    let steps = corpus.run(&["check"]).flat();
    assert!(steps.contains("taxonomy resolve"), "{steps}");
    assert!(!steps.contains(asks), "the block states it: {steps}");
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);

    corpus.write(DECLARATION, &with("  namespace: BETA\n"));
    let ran = corpus.run(&["taxonomy", "resolve"]);
    let text = ran.flat();
    assert_eq!(ran.code, Some(1), "{text}");
    assert!(
        text.contains(
            "states `ACME` in the `overlay` block, and `corpus.namespace` in \
             `.headwater/taxonomy.yml` states `BETA`. One corpus has one namespace, so neither \
             value wins."
        ),
        "{text}"
    );
}

/// The verbs that edit the declaration for another key leave the block as it
/// is: `vendor --expect` with a `version:` and a `digest:` nested in the
/// block, `init --harness`, and an `init` that refuses.
#[test]
fn a_verb_that_edits_the_declaration_keeps_the_bytes_of_the_block() {
    let nested = "  overlay:\n    override:\n      kinds.decision.write_when: |\n        \
                  version: 0.0.0\n        digest: sha256:none\n        # digest: sha256:<the \
                  digest the publisher printed>\n";
    // Before the pin and after it, because the verb writes beside `version:`.
    for (label, before) in [("before", true), ("after", false)] {
        let corpus = Corpus::new(&format!("block-writers-{label}"), Some("ACME"), None);
        let bare = corpus.read(DECLARATION);
        let version = bare
            .lines()
            .find(|line| line.starts_with("  version: "))
            .expect("the pin")
            .to_string();
        let placed = match before {
            true => format!("{nested}  version: 0.0.0\n"),
            false => format!("  version: 0.0.0\n{nested}"),
        };
        let text = bare.replacen(&format!("{version}\n"), &placed, 1);
        corpus.write(DECLARATION, &text);

        let artifact = corpus.0.join("artifact");
        std::fs::rename(corpus.0.join(STANDARD), &artifact).expect("the artifact moves");
        let release = corpus.read("artifact/release.yml");
        let digest = release
            .lines()
            .find_map(|line| line.trim().strip_prefix("digest: "))
            .expect("the release states its digest")
            .to_string();
        let artifact = artifact.to_str().expect("utf-8");
        corpus.passes(&["taxonomy", "vendor", artifact, "--expect", &digest]);
        assert_eq!(
            corpus.read(DECLARATION),
            text.replacen(
                "\n  version: 0.0.0\n",
                &format!("\n{version}\n  digest: {digest}\n"),
                1
            ),
            "{label}"
        );
        corpus.passes(&["taxonomy", "resolve"]);
        assert!(corpus.read(LOCK).contains("version: 0.0.0"), "{label}");

        let pinned = corpus.read(DECLARATION);
        let refused = corpus.run(&["init", "--package", "headwater/standard"]);
        assert_ne!(refused.code, Some(0), "{}", refused.flat());
        assert_eq!(corpus.read(DECLARATION), pinned, "{label}: init");
        assert!(!corpus.0.join(OVERLAY).exists(), "{label}: init");

        corpus.passes(&["init", "--harness", "--for", "codex"]);
        let after = corpus.read(DECLARATION);
        assert!(after.starts_with(&pinned) && after != pinned, "{after}");
        // The package has a projection for each tool (HW-DR-0203), so the line
        // that `init` added is the one difference from the lock.
        assert_eq!(stale(&corpus).len(), 1, "{label}: {:?}", stale(&corpus));
        corpus.passes(&["taxonomy", "resolve"]);
        assert!(stale(&corpus).is_empty(), "{label}: {:?}", stale(&corpus));
    }
}

/// One page with front matter that no shelf claims.
fn loose(title: &str) -> String {
    format!("---\ntitle: {title}\nsummary: A page.\nstatus: current\n---\n\n# {title}\n\nText.\n")
}

/// A corpus that draws each message which tells its reader to edit the
/// overlay: a bundle whose shelves no `shelf_index` names, and two pages in a
/// folder that no shelf claims.
fn advised(label: &str, overlay: &str) -> Corpus {
    let corpus = corpus(label, &format!("  bundles: [diataxis-site]\n{overlay}"));
    for title in ["One", "Two"] {
        let path = format!("docs/loose/{}.md", title.to_lowercase());
        corpus.write(&path, &loose(title));
    }
    corpus
}

/// The verbs whose text names the place of the overlay, each with the start
/// of the sentence that does, its end, and its exit code.
const ADVICE: [(&[&str], &str, &str, i32); 5] = [
    (
        &["generate"],
        "output: \"{shelf}/README.md\"}` under `add_to: projections:` in ",
        " ",
        0,
    ),
    (
        &["generate", "--check"],
        "output: \"{shelf}/README.md\"}` under `add_to: projections:` in ",
        " ",
        0,
    ),
    (
        &["infer"],
        "Put it under the `add:` key of ",
        ", then run `headwater taxonomy resolve` and run",
        0,
    ),
    (
        &["infer", "--headers", "docs/loose"],
        "Declare a shelf for it under `add:` in ",
        ", run `headwater taxonomy resolve`, and run this again",
        1,
    ),
    (
        &["new", "specification", "--title", "X"],
        "Add these two lines under `add:` in ",
        ", in place of `{}` if the block is empty, then run",
        1,
    ),
];

/// **The decisive case of #2759.** Each message that tells its reader to edit
/// the overlay names the place this declaration states, in each form, and no
/// output names a file that nothing reads.
#[test]
fn each_message_names_the_place_that_the_declaration_states() {
    const IN_BLOCK: &str = "the `overlay` block of `.headwater/taxonomy.yml`";
    const NO_BLOCK: &str =
        "an `overlay:` block that you write below `taxonomy:` in `.headwater/taxonomy.yml`";
    for (label, overlay, quoted, bare) in [
        ("block", block("add: {}"), IN_BLOCK, IN_BLOCK),
        (
            "elsewhere",
            "  overlay: conf/ours.yml\n".to_string(),
            "`conf/ours.yml`",
            "conf/ours.yml",
        ),
        ("none", String::new(), NO_BLOCK, NO_BLOCK),
        (
            "default",
            path(),
            "`.headwater/overlay.yml`",
            ".headwater/overlay.yml",
        ),
    ] {
        let corpus = advised(&format!("advice-{label}"), &overlay);
        match label {
            "elsewhere" => corpus.write("conf/ours.yml", "add: {}\n"),
            "default" => corpus.write(OVERLAY, "add: {}\n"),
            _ => {}
        }
        let mut said = vec![corpus.passes(&["taxonomy", "resolve"])];
        for (arguments, before, after, code) in ADVICE {
            let ran = corpus.run(arguments);
            assert_eq!(ran.code, Some(code), "{label}: {}", ran.flat());
            let place = if arguments[0] == "generate" {
                quoted
            } else {
                bare
            };
            let expected = format!("{before}{place}{after}");
            assert!(
                ran.flat().contains(&expected),
                "{label}, {arguments:?} says `{expected}`: {}",
                ran.flat()
            );
            said.push(ran);
        }
        said.push(corpus.passes(&["check"]));
        said.push(corpus.passes(&["taxonomy", "validate"]));
        if label != "default" {
            for ran in &said {
                assert!(!ran.flat().contains(OVERLAY), "{label}: {}", ran.flat());
            }
        }
    }
}

/// The lines of `text` from the first that opens with `from`, after its
/// indentation, to the next blank line.
fn printed(text: &str, from: &str) -> String {
    let mut lines = text.lines();
    let first = lines
        .find(|line| line.trim_start().starts_with(from))
        .unwrap_or_else(|| panic!("a line opens with `{from}`: {text}"));
    let mut out = format!("{first}\n");
    for line in lines.take_while(|line| !line.is_empty()) {
        out.push_str(&format!("{line}\n"));
    }
    out
}

/// The fragment of `infer` and the two lines of `new` go below `add:` as they
/// are printed, in a block, in a block that the reader has to write, and in a
/// file.
#[test]
fn a_printed_fragment_pastes_under_add_without_an_edit() {
    for (label, overlay) in [
        ("block", block("add: {}")),
        ("none", String::new()),
        ("file", "  overlay: conf/ours.yml\n".to_string()),
    ] {
        let corpus = advised(&format!("paste-{label}"), &overlay);
        if label == "file" {
            corpus.write("conf/ours.yml", "add: {}\n");
        }
        corpus.passes(&["taxonomy", "resolve"]);
        let fragment = printed(&corpus.passes(&["infer"]).out, "# docs/loose");
        let refused = corpus.run(&["new", "specification", "--title", "X"]).err;
        let lines = printed(&refused, "identifier_schemes.specification_id:");
        assert_eq!(lines.lines().count(), 2, "{refused}");
        match label {
            "block" => edit(
                &corpus,
                "    add: {}\n",
                &format!("    add:\n{fragment}{lines}"),
            ),
            "none" => edit(
                &corpus,
                "  location:",
                &format!("  overlay:\n    add:\n{fragment}{lines}  location:"),
            ),
            _ => corpus.write("conf/ours.yml", &format!("add:\n{fragment}{lines}")),
        }
        corpus.passes(&["taxonomy", "resolve"]);
        let lock = corpus.read(LOCK);
        for declared in ["  loose:", "  specification_id:"] {
            assert!(lock.contains(declared), "{label}: the lock has {declared}");
        }
        corpus.passes(&["new", "specification", "--title", "X"]);
    }
}

/// The findings of `check` on an overlay file that nothing reads, as
/// `(severity, path, message, remediation)`. The run is strict and exits 0,
/// because the finding is a warning.
fn unread(corpus: &Corpus) -> Vec<[String; 4]> {
    let ran = corpus.passes(&["check", "--strict", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
    let findings = report
        .value
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|node| node.value.as_seq())
        .expect("the report lists findings");
    let mut found = Vec::new();
    for finding in findings.iter().filter_map(|node| node.value.as_map()) {
        let field = |key: &str| {
            finding
                .get(key)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .unwrap_or_else(|| panic!("the finding states `{key}`"))
        };
        if field("rule") == "taxonomy.overlay.unread" {
            found.push(["severity", "path", "message", "remediation"].map(field));
        }
    }
    found
}

/// Each reader reports the file once, or none does: `check` in both formats,
/// and one line of standard error from `resolve`, `resolve --check` and
/// `validate`. Standard output is the same with the file and without it.
fn reported(corpus: &Corpus, label: &str, state: Option<(&str, &str)>) {
    let expected: Vec<[String; 4]> = state
        .iter()
        .map(|(why, remedy)| ["warn", OVERLAY, why, remedy].map(str::to_string))
        .collect();
    assert_eq!(unread(corpus), expected, "{label}");
    let text = corpus.passes(&["check"]).flat();
    let line = state.map(|(why, remedy)| {
        assert!(text.contains(why), "{label}: {text}");
        format!("headwater: {OVERLAY}: {why}. To correct it, {remedy}\n")
    });
    assert_eq!(
        text.contains("so nothing reads this file"),
        state.is_some(),
        "{label}: {text}"
    );
    for arguments in [
        &["taxonomy", "resolve"][..],
        &["taxonomy", "resolve", "--check"],
        &["taxonomy", "validate"],
    ] {
        let ran = corpus.passes(arguments);
        assert!(!ran.out.contains("nothing reads"), "{label}: {}", ran.out);
        let said: String = ran
            .err
            .lines()
            .filter(|line| line.contains("nothing reads"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(
            said,
            line.clone().unwrap_or_default(),
            "{label}, {arguments:?}"
        );
    }
}

/// An overlay file at the default path that the declaration does not name is
/// one warning, in each of the three states, and the file gone is none.
#[test]
fn an_overlay_file_that_the_declaration_does_not_name_is_reported() {
    for (label, overlay, why, remedy) in [
        (
            "block",
            block("add: {}"),
            "`taxonomy.overlay` in `.headwater/taxonomy.yml` holds the overlay as a block, so \
             nothing reads this file",
            "move what you want to keep into the block, then delete this file",
        ),
        (
            "elsewhere",
            "  overlay: conf/ours.yml\n".to_string(),
            "`taxonomy.overlay` in `.headwater/taxonomy.yml` names `conf/ours.yml`, so nothing \
             reads this file",
            "move what you want to keep into `conf/ours.yml`, then delete this file",
        ),
        (
            "none",
            String::new(),
            "`.headwater/taxonomy.yml` has no `taxonomy.overlay` key, so nothing reads this file",
            "write `overlay: .headwater/overlay.yml` below `taxonomy:` in \
             `.headwater/taxonomy.yml` to use this file, or delete it",
        ),
    ] {
        let corpus = corpus(&format!("unread-{label}"), &overlay);
        corpus.write("conf/ours.yml", "add: {}\n");
        corpus.passes(&["taxonomy", "resolve"]);
        reported(&corpus, label, None);
        // The bytes are no overlay, and nothing reads them.
        corpus.write(OVERLAY, "- not an overlay\n");
        reported(&corpus, label, Some((why, remedy)));
        std::fs::remove_file(corpus.0.join(OVERLAY)).expect("the file goes");
        reported(&corpus, label, None);
        // A directory at that path is no overlay file.
        std::fs::create_dir(corpus.0.join(OVERLAY)).expect("a directory");
        reported(&corpus, label, None);
    }
}

/// The remedy where the declaration has no key is one that works.
#[test]
fn the_remedy_of_an_unnamed_overlay_file_makes_the_engine_read_it() {
    let corpus = corpus("unread-remedy", "");
    corpus.write(OVERLAY, OPERATIONS);
    corpus.passes(&["taxonomy", "resolve"]);
    assert_eq!(unread(&corpus).len(), 1);
    assert!(!corpus.read(LOCK).contains(PRESENT[0]));
    edit(&corpus, "taxonomy:\n", &format!("taxonomy:\n{}", path()));
    corpus.passes(&["taxonomy", "resolve"]);
    reported(&corpus, "remedy", None);
    assert!(corpus.read(LOCK).contains(PRESENT[0]));
}

/// A declaration that names the default file in any way is silent.
#[test]
fn a_default_overlay_file_that_the_declaration_names_is_silent() {
    for (label, named) in [
        ("plain", OVERLAY),
        ("dotted", "./.headwater/overlay.yml"),
        ("climbing", ".headwater/packages/../overlay.yml"),
    ] {
        let corpus = corpus(&format!("named-{label}"), &format!("  overlay: {named}\n"));
        corpus.write(OVERLAY, "add: {}\n");
        corpus.passes(&["taxonomy", "resolve"]);
        reported(&corpus, label, None);
    }
}

/// A symbolic link between the two paths, in either direction, is one file.
#[cfg(unix)]
#[test]
fn a_link_between_the_declared_overlay_and_the_default_one_is_silent() {
    use std::os::unix::fs::symlink;
    for (label, file, link, to) in [
        ("to-default", OVERLAY, "ours.yml", ".headwater/overlay.yml"),
        ("from-default", "ours.yml", OVERLAY, "../ours.yml"),
    ] {
        let corpus = corpus(&format!("link-{label}"), "  overlay: ours.yml\n");
        corpus.write(file, "add: {}\n");
        symlink(to, corpus.0.join(link)).expect("the link is made");
        corpus.passes(&["taxonomy", "resolve"]);
        reported(&corpus, label, None);
    }
}

/// The file is in the read set while it is reported, under the digest of its
/// bytes, and only then. So `gate` sees it go.
#[test]
fn the_read_set_holds_an_unread_overlay_file_while_it_is_there() {
    let corpus = corpus("unread-read-set", &block("add: {}"));
    corpus.passes(&["taxonomy", "resolve"]);
    let set = |corpus: &Corpus| {
        let to = corpus.0.join("set.json");
        let to = to.to_str().expect("utf-8");
        corpus.passes(&["check", "--strict", "--read-set", to]);
        corpus.read("set.json")
    };
    let without = set(&corpus);
    assert!(!without.contains(OVERLAY), "{without}");
    corpus.write(OVERLAY, "add: {}\n");
    let with = set(&corpus);
    let digest = headwater_hash::digest(b"add: {}\n");
    let at = with.find(OVERLAY).expect("the read set names the file");
    assert!(with[at..].contains(&digest), "{digest}: {with}");
}

/// A declared path is text of the adopter, so no output carries its control
/// character, and JSON gives the path back exactly.
#[cfg(unix)]
#[test]
fn a_control_character_in_the_declared_path_is_printed_as_text() {
    const HOSTILE: &str = "conf/a\tb.yml";
    const VISIBLE: &str = "conf/a\\tb.yml";
    let corpus = advised("hostile", "  overlay: \"conf/a\\tb.yml\"\n");
    corpus.write(HOSTILE, "add: {}\n");
    corpus.write(OVERLAY, "add: {}\n");
    let mut said = vec![corpus.passes(&["taxonomy", "resolve"]).err];
    for (arguments, ..) in ADVICE {
        let ran = corpus.run(arguments);
        said.push(format!("{}{}", ran.out, ran.err));
    }
    said.push(corpus.passes(&["check"]).out);
    said.push(corpus.passes(&["taxonomy", "validate"]).err);
    for text in &said {
        let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(one.contains(VISIBLE), "{text}");
        assert!(!text.contains(HOSTILE), "{text}");
    }
    let found = unread(&corpus);
    assert!(found[0][2].contains(HOSTILE), "{found:?}");

    let escape = corpus_named_with_an_escape();
    let line = escape.passes(&["taxonomy", "resolve"]).err;
    assert!(line.contains("conf/\\x1b[31m.yml"), "{line}");
    assert!(!line.contains('\u{1b}'), "{line}");
}

#[cfg(unix)]
fn corpus_named_with_an_escape() -> Corpus {
    let corpus = corpus("escape", "  overlay: \"conf/\\e[31m.yml\"\n");
    corpus.write("conf/\u{1b}[31m.yml", "add: {}\n");
    corpus.write(OVERLAY, "add: {}\n");
    corpus
}

/// The refusal of a declared overlay file that is not there prints a control
/// character of its path as visible text (#2699).
#[test]
fn a_missing_overlay_file_is_named_with_visible_text() {
    let corpus = corpus("missing-escape", "  overlay: \"conf/\\e.yml\"\n");
    let ran = corpus.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert!(
        ran.flat()
            .contains("`taxonomy.overlay` names `conf/\\x1b.yml`, and that file is not there"),
        "{}",
        ran.err
    );
    assert!(!ran.flat().contains('\u{1b}'), "{:?}", ran.err);
}

/// The lock reads back the overlay path that the declaration states (#2699).
/// A lock that wrote the path with no quotation marks did not load for the
/// first four names, and it named another file for the fifth.
#[cfg(unix)]
#[test]
fn a_lock_reads_back_each_declared_overlay_path() {
    for (label, written, name) in [
        ("escape", r"o\e.yml", "o\u{1b}.yml"),
        ("delete", r"o\x7f.yml", "o\u{7f}.yml"),
        ("noncharacter", r"o\uFFFE.yml", "o\u{fffe}.yml"),
        ("colon", "o: v.yml", "o: v.yml"),
        ("comment", "o #v.yml", "o #v.yml"),
    ] {
        let corpus = corpus(
            &format!("reads-back-{label}"),
            &format!("  overlay: \".headwater/{written}\"\n"),
        );
        let file = format!(".headwater/{name}");
        corpus.write(&file, "add: {}\n");
        corpus.passes(&["taxonomy", "resolve"]);
        corpus.passes(&["taxonomy", "resolve", "--check"]);
        corpus.passes(&["check", "--strict"]);

        corpus.write(&file, "add: {}\n# An edit that nobody resolved.\n");
        let found = stale(&corpus);
        assert_eq!(found.len(), 1, "{label}: {found:?}");
    }
}
