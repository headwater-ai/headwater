// SPDX-License-Identifier: Apache-2.0
//! The decisive fixture for #952: a `governs` edge goes suspect when the bytes
//! it reaches change.
//!
//! #946 fixed a hook, and six documents that govern that hook stayed wrong in
//! silence, because `relation.target.suspect` instantiated only over a
//! relation an importer writes and `source-tree` answered no revision. The
//! design is the governs evaluation's "Aging" section: an edge records a
//! digest of what it reached, and a later run compares the digest against the
//! bytes that are there now.
//!
//! The case table is `engine/crates/import/tests/drift.rs`'s, moved from a
//! snapshot's revision to a digest of working-tree bytes. Each case builds its
//! corpus in a scratch directory keyed on its own label and the pid, because
//! cargo runs the cases of one target as threads of one process.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::change::{Change, Unbound};
use headwater_check::{Cache, Context, Date, Declared, Observations, Patch, Register, Run, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use std::path::{Path, PathBuf};

const RULE: &str = headwater_check::suspect::RULE;
const LOCK: &str = "sha256:governs-suspect-fixture";
const TODAY: &str = "2026-09-24";
const YESTERDAY: &str = "2026-09-23";
const TOMORROW: &str = "2026-09-25";
const DOCUMENT: &str = "governs-suspect/hooks.md";
/// A second governing document, which no change in this file re-verifies.
const OTHER: &str = "governs-suspect/other.md";

/// The four hook files #946 touched, with the bytes each one starts at.
const HOOKS: [(&str, &str); 4] = [
    (
        ".githooks/pre-commit",
        "#!/bin/sh\nexec headwater check --strict\n",
    ),
    (
        ".githooks/merge-regenerate",
        "#!/bin/sh\nexec headwater generate\n",
    ),
    (
        ".claude/hooks/write.sh",
        "#!/bin/sh\n. .claude/hooks/lib.sh\n",
    ),
    (
        ".claude/hooks/lib.sh",
        "refuse() { printf '%s\\n' \"$1\"; }\n",
    ),
];

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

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

fn scratch(label: &str) -> Scratch {
    let root = Scratch(std::env::temp_dir().join(format!(
        "headwater-governs-suspect-{label}-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&root);
    for (path, bytes) in HOOKS {
        write(&root, path, bytes);
    }
    root
}

fn write(root: &Path, path: &str, bytes: &str) {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().expect("a parent")).expect("the directory creates");
    std::fs::write(at, bytes).expect("the file writes");
}

/// The digest of what a set of tree entries holds, computed here from the
/// bytes and not through the resolver, so that the definition the resolver
/// implements is pinned by a second statement of it: each entry's relative
/// path and the digest of its bytes, sorted by path, one line each.
fn expected(root: &Path, paths: &[&str]) -> String {
    let mut sorted: Vec<&str> = paths.to_vec();
    sorted.sort_unstable();
    let mut manifest = String::new();
    for path in sorted {
        let bytes = std::fs::read(root.join(path)).expect("the governed file reads");
        manifest.push_str(path);
        manifest.push('\0');
        manifest.push_str(&headwater_hash::digest(&bytes));
        manifest.push('\n');
    }
    headwater_hash::digest(manifest.as_bytes())
}

/// A governing document, with `entries` written verbatim under `governs:`.
fn document(root: &Path, last_verified: &str, entries: &[String]) {
    write(root, DOCUMENT, &text_of("hooks", last_verified, entries));
}

/// The bytes of a governing document with the slug `slug`.
fn text_of(slug: &str, last_verified: &str, entries: &[String]) -> String {
    let mut text = format!(
        "---\nid: GS-FIX-{slug}\nstatus: current\nstatus_since: 2026-01-05\nlast_verified: \
         {last_verified}\nsummary: governs the hooks a commit runs\nrelations:\n  governs:\n"
    );
    for entry in entries {
        text.push_str(entry);
        text.push('\n');
    }
    text.push_str("---\n\n# Governs the hooks\n\nThe hooks a commit runs.\n");
    text
}

/// A change that carries each document at `path`, with the version that stood
/// before it: the bytes given, or nothing where the change adds the document.
/// The prior bytes are handed to the reader directly, so no file stands for
/// them.
fn change(entries: &[(&str, Option<String>)]) -> Change {
    stated(entries, &[])
}

/// [`change`], and a `verified` line for each path in `verified`: the change
/// states that its author re-read that document, whether or not it carries it
/// (#1376).
fn stated(entries: &[(&str, Option<String>)], verified: &[&str]) -> Change {
    edges(entries, verified, &[])
}

/// [`stated`], and a `verified\t<document>\t<target>` line for each pair in
/// `edges`: the change states that its author re-read that one edge (#1520).
fn edges(entries: &[(&str, Option<String>)], verified: &[&str], edges: &[(&str, &str)]) -> Change {
    let mut manifest = String::from("headwater change 1\n");
    for (path, prior) in entries {
        match prior {
            Some(_) => manifest.push_str(&format!("prior\t{path}\tprior/{path}\n")),
            None => manifest.push_str(&format!("added\t{path}\n")),
        }
    }
    for path in verified {
        manifest.push_str(&format!("verified\t{path}\n"));
    }
    for (document, target) in edges {
        manifest.push_str(&format!("verified\t{document}\t{target}\n"));
    }
    let priors: Vec<(String, String)> = entries
        .iter()
        .filter_map(|(path, prior)| prior.clone().map(|bytes| (format!("prior/{path}"), bytes)))
        .collect();
    Unbound::read(&manifest, |source: &Path| {
        priors
            .iter()
            .find(|(known, _)| Path::new(known) == source)
            .map(|(_, bytes)| bytes.clone().into_bytes())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    })
    .expect("the manifest reads")
    .bind(|_| true)
}

/// One row of a case table: its label, the change it runs under, and the
/// targets whose edge it expects stamped.
type Row<'a> = (&'a str, &'a dyn Fn() -> Change, Vec<&'a str>);

/// The hook the recorded document governs, which most cases change.
const LIB: &str = ".claude/hooks/lib.sh";

/// A change entry that names [`LIB`] with the bytes it held under `root`
/// before a case changes it: the change carries the target, so a re-verified
/// document's edge onto it may be stamped (#1520). Read it before the write.
fn named_lib(root: &Path) -> impl Fn() -> (&'static str, Option<String>) {
    let before = std::fs::read_to_string(root.join(LIB)).expect("the hook reads");
    move || (LIB, Some(before.clone()))
}

/// A change that names the document at `path` with a prior version that does
/// not open. The change then states nothing about the document, so no stamp
/// may be offered: reading the failure as an added document would record a
/// verification nobody stated.
fn unreadable(path: &str) -> Change {
    Unbound::read(
        &format!("headwater change 1\nprior\t{path}\tprior/missing\n"),
        |_: &Path| Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
    )
    .expect("the manifest reads")
    .bind(|_| true)
}

/// The same document as it stood yesterday: every entry as it is now, and the
/// freshness facet one day earlier. A change that carries this as the prior
/// version states that its author re-read the document.
fn yesterday(slug: &str, entries: &[String]) -> String {
    text_of(slug, YESTERDAY, entries)
}

/// Every hook, each entry carrying the digest of its bytes as they are now.
fn recorded(root: &Path) -> Vec<String> {
    HOOKS
        .iter()
        .map(|(path, _)| {
            format!(
                "    - to: {path}\n      verified_revision: \"{}\"",
                expected(root, &[path])
            )
        })
        .collect()
}

fn taxonomy() -> String {
    std::fs::read_to_string(fixtures_dir().join("governs-suspect.taxonomy.yml"))
        .expect("the fixture taxonomy")
}

fn run(root: &Path, today: &str, cache: &mut Cache) -> Run {
    run_under(root, today, cache, &taxonomy())
}

fn run_under(root: &Path, today: &str, cache: &mut Cache, source: &str) -> Run {
    run_in(root, &at(today), cache, source)
}

fn at(today: &str) -> Context {
    Context::at(Date::parse(today).expect("the date parses"))
}

/// A run under a context the case states, so that a change can be passed.
fn run_in(root: &Path, ctx: &Context, cache: &mut Cache, source: &str) -> Run {
    let corpus = Corpus::new(root, "governs-suspect");
    let value = headwater_yaml::load(source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let taxonomy = Taxonomy::read(&value).expect("the taxonomy reads");
    let declarations = Declarations::read(&value).expect("the declarations read");
    let register = Register::read(&value).expect("the register reads");
    let shape = Shape::read(&value).expect("the shape reads");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    headwater_check::run(
        &taken,
        &graph,
        &Declared {
            lock: LOCK,
            taxonomy: &taxonomy,
            shape: &shape,
            relations: &declarations,
            config: &config,
            register: &register,
            adoption: None,
            observations: &Observations::empty(),
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: None,
            harvests: &[],
            imports: &[],
            source: "engine/crates/check/fixtures/governs-suspect.taxonomy.yml",
        },
        &headwater_check::claim::Claims::empty(),
        ctx,
        cache,
    )
}

fn cold(root: &Path, today: &str) -> Run {
    run(root, today, &mut Cache::disabled())
}

fn suspect(run: &Run) -> Vec<&headwater_check::finding::Finding> {
    run.findings.iter().filter(|f| f.rule == RULE).collect()
}

/// The count of instances of this rule a run made, from its coverage.
fn instances(run: &Run) -> usize {
    run.instances
        .iter()
        .filter(|instance| instance.rule == RULE)
        .count()
}

/// Push a file's modification time forward without touching a byte of it.
fn touch(path: &Path) {
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3_600);
    std::fs::File::options()
        .write(true)
        .open(path)
        .expect("the file opens")
        .set_modified(later)
        .expect("the modification time sets");
}

/// The decisive case, #946 replayed: four hooks, each recorded, then a touch,
/// then one byte.
#[test]
fn one_changed_byte_in_one_hook_is_one_suspect_entry_and_a_touch_is_none() {
    let root = scratch("decisive");
    document(&root, TODAY, &recorded(&root));

    // Run 1. Every entry matches the bytes it reached.
    let first = cold(&root, TODAY);
    assert!(suspect(&first).is_empty(), "{:?}", suspect(&first));
    assert_eq!(
        instances(&first),
        HOOKS.len(),
        "one instance per governs entry, suspect or not"
    );

    // Run 2. Every hook is touched and no byte moves.
    for (path, _) in HOOKS {
        touch(&root.join(path));
    }
    let second = cold(&root, TODAY);
    assert!(
        suspect(&second).is_empty(),
        "a modification time is not content: {:?}",
        suspect(&second)
    );

    // Run 3. One byte of one hook changes.
    write(
        &root,
        ".githooks/pre-commit",
        "#!/bin/sh\nexec headwater check --strict \n",
    );
    let third = cold(&root, TODAY);
    let reported = suspect(&third);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(
        reported[0].path, DOCUMENT,
        "reported at the declaring document"
    );
    assert!(
        reported[0].message.contains(".githooks/pre-commit"),
        "{}",
        reported[0].message
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// HW-OBL-0117's argument: the revision is part of the cache key, so a warm
/// cache cannot serve the verdict the changed byte falsified.
#[test]
fn a_warm_cache_reports_the_changed_byte_too() {
    let root = scratch("warm");
    document(&root, TODAY, &recorded(&root));

    let mut cache = Cache::at(&root, LOCK, &headwater_check::rules_digest());
    let first = run(&root, TODAY, &mut cache);
    assert!(suspect(&first).is_empty(), "{:?}", suspect(&first));
    cache.write(&root).expect("the cache writes");

    write(
        &root,
        ".githooks/pre-commit",
        "#!/bin/sh\nexec headwater check --strict \n",
    );
    let mut cache = Cache::at(&root, LOCK, &headwater_check::rules_digest());
    let warm = run(&root, TODAY, &mut cache);
    assert!(cache.report().hits > 0, "the second run read the cache");
    let reported = suspect(&warm);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert!(reported[0].message.contains(".githooks/pre-commit"));
    let _ = std::fs::remove_dir_all(&root);
}

/// Two trees that hold the same bytes at different modification times report
/// one digest, and one changed byte reports another.
#[test]
fn the_digest_is_a_function_of_bytes_and_not_of_modification_time() {
    let one = scratch("bytes-one");
    let two = scratch("bytes-two");
    touch(&two.join(".githooks/pre-commit"));
    let resolve = |root: &Path| {
        let corpus = Corpus::new(root, "governs-suspect");
        match Resolvers::over(&corpus)
            .get("source-tree")
            .expect("a source-tree resolver")
            .resolve(".githooks/pre-commit")
        {
            headwater_graph::anchors::Binding::Resolved { revision, .. } => revision,
            other => panic!("the hook resolves: {other:?}"),
        }
    };
    let first = resolve(&one);
    assert!(first.get().is_some(), "a bound file reports a revision");
    assert_eq!(first, resolve(&two));
    assert_eq!(
        first.get(),
        Some(expected(&one, &[".githooks/pre-commit"]).as_str())
    );

    write(
        &two,
        ".githooks/pre-commit",
        "#!/bin/sh\nexec headwater check --strict \n",
    );
    assert_ne!(first, resolve(&two));
    let _ = std::fs::remove_dir_all(&one);
    let _ = std::fs::remove_dir_all(&two);
}

/// An entry with no recorded revision keeps the deliberate silence in a run
/// that carries no change, on any date, and in a run whose change carries the
/// document with its freshness facet unmoved: no finding and no patch. The
/// date of `last_verified` alone decides nothing (#1259).
#[test]
fn an_unrecorded_entry_the_change_did_not_re_verify_is_silent() {
    let entries = ["    - .githooks/pre-commit".to_string()];
    let root = scratch("unrecorded-unstated");
    document(&root, TODAY, &entries);
    for (label, ctx) in [
        ("no change, same day", at(TODAY)),
        ("no change, a later day", at(TOMORROW)),
        (
            "a change that left the facet",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(text_of("hooks", TODAY, &[])))])),
        ),
        (
            "a change that names another document",
            at(TODAY).scoped_to(change(&[(OTHER, None)])),
        ),
        (
            "a change whose prior version of the document does not open",
            at(TODAY).scoped_to(unreadable(DOCUMENT)),
        ),
        // An edge line about another target says nothing about this edge.
        (
            "a stated edge onto another target",
            at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, ".githooks/commit-msg")])),
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        assert!(suspect(&ran).is_empty(), "{label}: {:?}", suspect(&ran));
    }
}

/// An entry with no recorded revision, on a document the change re-verified,
/// is the one advisory the rule raises over an unrecorded edge, and its patch
/// records the digest the edge reaches now. A change that adds the document
/// re-verified it too, because its author wrote every line of it.
#[test]
fn an_unrecorded_entry_the_change_re_verified_offers_the_digest() {
    let entries = ["    - .githooks/pre-commit".to_string()];
    let root = scratch("unrecorded-restated");
    document(&root, TODAY, &entries);
    for (label, ctx) in [
        (
            "a moved facet",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
        ),
        (
            "a moved facet, read a day later",
            at(TOMORROW).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
        ),
        (
            "an added document",
            at(TODAY).scoped_to(change(&[(DOCUMENT, None)])),
        ),
        // The prior version carries no freshness facet and the document
        // now has one: a first value states a re-reading (#2530).
        (
            "a first value",
            at(TODAY).scoped_to(change(&[(
                DOCUMENT,
                Some(
                    text_of("hooks", TODAY, &entries)
                        .replace(&format!("last_verified: {TODAY}\n"), ""),
                ),
            )])),
        ),
        // A `verified` line that names the edge states its re-reading, with
        // the document neither carried nor named on its own (#1520).
        (
            "a stated edge",
            at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, ".githooks/pre-commit")])),
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(
            reported[0].severity,
            headwater_check::finding::Severity::Info
        );
        let digest = expected(&root, &[".githooks/pre-commit"]);
        match &reported[0].patch {
            Some(Patch::Half {
                path,
                relation,
                id,
                members,
                attributes,
            }) => {
                assert_eq!(members, &None, "a scalar target carries no members");
                assert_eq!(path, DOCUMENT);
                assert_eq!(relation, "governs");
                assert_eq!(id, ".githooks/pre-commit");
                assert_eq!(attributes, &vec![("verified_revision".to_string(), digest)]);
            }
            other => panic!("{label}: a patch that records the digest: {other:?}"),
        }
    }
}

/// The decisive fixture for #2530. The document stands at yesterday with one
/// unrecorded entry, and the change carries a prior version that reads today.
/// That is what a base revision ahead of the working tree shows for a document
/// that only the base changed: the facet moved backward, and nobody re-read
/// the document. So the rule offers nothing. Before the fix any difference in
/// the facet counted as a re-reading, and the run offered the stamp.
#[test]
fn a_freshness_facet_that_moved_backward_states_no_re_reading() {
    let entries = ["    - .githooks/pre-commit".to_string()];
    let root = scratch("unrecorded-backward");
    document(&root, YESTERDAY, &entries);
    for (label, ctx) in [
        (
            "a facet moved backward",
            at(TODAY).scoped_to(change(&[(
                DOCUMENT,
                Some(text_of("hooks", TODAY, &entries)),
            )])),
        ),
        (
            "a facet moved backward, with the target named",
            at(TODAY).scoped_to(change(&[
                (DOCUMENT, Some(text_of("hooks", TODAY, &entries))),
                (".githooks/pre-commit", Some("exit 1\n".to_string())),
            ])),
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        assert!(suspect(&ran).is_empty(), "{label}: {:?}", suspect(&ran));
    }
}

/// A moved digest is a warning in every run. It carries the patch that
/// records the new digest only where the change re-verified the document that
/// declares the edge and names the edge's target. Without a change, where the
/// change left the facet where it stood, or where it names no target, it
/// carries none, because the patch would record a verification that nobody
/// stated (#1520).
#[test]
fn a_moved_digest_is_fixable_only_on_a_document_the_change_re_verified() {
    let root = scratch("moved");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    let lib = named_lib(&root);
    write(&root, LIB, "refuse() { :; }\n");
    for (label, ctx, fixable) in [
        (
            "re-verified",
            at(TODAY).scoped_to(change(&[
                (DOCUMENT, Some(yesterday("hooks", &entries))),
                lib(),
            ])),
            true,
        ),
        // The document re-verified and the hook it governs not named: each
        // edge carries its own stamp, and nobody stated this one (#1520).
        (
            "re-verified, target unnamed",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
            false,
        ),
        ("no change", at(TODAY), false),
        (
            "facet unmoved",
            at(TODAY).scoped_to(change(&[(
                DOCUMENT,
                Some(text_of("hooks", TODAY, &entries)),
            )])),
            false,
        ),
        // The prior version reads a later date than the document does, which
        // is what a base ahead of the working tree shows. Nobody re-read the
        // document, so the named target earns no stamp (#2530).
        (
            "facet moved backward, target named",
            at(TODAY).scoped_to(change(&[
                (DOCUMENT, Some(text_of("hooks", TOMORROW, &entries))),
                lib(),
            ])),
            false,
        ),
        // A second change on the day the document was last stamped: its
        // freshness facet already reads today, so the author cannot move it,
        // and the change states the re-verification instead (#1376).
        (
            "same day, stated",
            at(TODAY).scoped_to(stated(
                &[(DOCUMENT, Some(text_of("hooks", TODAY, &entries))), lib()],
                &[DOCUMENT],
            )),
            true,
        ),
        // An author who re-read the document and changed nothing in it.
        (
            "stated, not carried",
            at(TODAY).scoped_to(stated(&[lib()], &[DOCUMENT])),
            true,
        ),
        (
            "stated, target unnamed",
            at(TODAY).scoped_to(stated(&[], &[DOCUMENT])),
            false,
        ),
        // A statement about another document says nothing about this one.
        (
            "stated elsewhere",
            at(TODAY).scoped_to(stated(
                &[(DOCUMENT, Some(text_of("hooks", TODAY, &entries)))],
                &[OTHER],
            )),
            false,
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(
            reported[0].severity,
            headwater_check::finding::Severity::Warn
        );
        assert_eq!(
            reported[0].patch.is_some(),
            fixable,
            "{label}: {:?}",
            reported[0].patch
        );
        if let Some(Patch::Half { attributes, .. }) = &reported[0].patch {
            assert_eq!(
                attributes,
                &vec![(
                    "verified_revision".to_string(),
                    expected(&root, &[".claude/hooks/lib.sh"])
                )]
            );
        }
    }
}

/// The decisive fixture for #1259. Two documents are both verified today and
/// both govern a file that moved. The change re-verified one of them. Only
/// that one is offered a stamp, on the day of the run and on the day after,
/// and a run with no change offers neither. Before the fix the clock decided,
/// so the document the change never touched was stamped too.
#[test]
fn a_stamp_is_offered_only_on_the_document_the_change_re_verified() {
    let root = scratch("two-verified-today");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    write(&root, OTHER, &text_of("other", TODAY, &entries));
    let lib = named_lib(&root);
    write(&root, LIB, "refuse() { :; }\n");
    // The change names the hook both documents govern, and re-verified one of
    // them: a named target stamps nothing on a document nobody re-read.
    let re_verified = || change(&[(DOCUMENT, Some(yesterday("hooks", &entries))), lib()]);
    for (label, ctx, stamped) in [
        ("today", at(TODAY).scoped_to(re_verified()), vec![DOCUMENT]),
        (
            "tomorrow",
            at(TOMORROW).scoped_to(re_verified()),
            vec![DOCUMENT],
        ),
        ("no change", at(TODAY), vec![]),
        (
            "target unnamed",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
            vec![],
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 2, "{label}: {reported:?}");
        let patched: Vec<&str> = reported
            .iter()
            .filter(|finding| finding.patch.is_some())
            .map(|finding| finding.path.as_str())
            .collect();
        assert_eq!(patched, stamped, "{label}");
    }
}

/// The decisive fixture for #1520. One document governs two hooks, both hooks
/// change, and so both edges go suspect. A re-verification of the document
/// stamps only the edge whose target the person re-read: the change names
/// the target with an `added` or a `prior` line, or a `verified` line names
/// the edge. Before the fix a moved `last_verified` stamped both edges, which
/// is how HW-PD-0020 was stamped onto a `ci.yml` its author never read (#1484).
#[test]
fn a_re_verified_document_stamps_only_the_edge_whose_target_the_change_names() {
    const WRITE: &str = ".claude/hooks/write.sh";
    let root = scratch("named-target");
    let entries: Vec<String> = recorded(&root)
        .into_iter()
        .filter(|entry| entry.contains(LIB) || entry.contains(WRITE))
        .collect();
    assert_eq!(entries.len(), 2);
    document(&root, TODAY, &entries);
    let lib_before = std::fs::read_to_string(root.join(LIB)).expect("the hook reads");
    write(&root, LIB, "refuse() { :; }\n");
    write(&root, WRITE, "#!/bin/sh\nexit 0\n");
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    // Each change is made inside the loop, so that a row the manifest reader
    // refuses fails as that row and not before the first one runs.
    let rows: [Row<'_>; 7] = [
        (
            "the change carries one target",
            &|| change(&[moved(), (LIB, Some(lib_before.clone()))]),
            vec![LIB],
        ),
        (
            "the change adds one target",
            &|| change(&[moved(), (LIB, None)]),
            vec![LIB],
        ),
        (
            "a verified line names one edge",
            &|| edges(&[], &[], &[(DOCUMENT, WRITE)]),
            vec![WRITE],
        ),
        (
            "a moved facet names no target",
            &|| change(&[moved()]),
            vec![],
        ),
        (
            "a stated document names no target",
            &|| stated(&[], &[DOCUMENT]),
            vec![],
        ),
        (
            "a named target on a document nobody re-read",
            &|| change(&[(LIB, Some(lib_before.clone()))]),
            vec![],
        ),
        (
            "a verified line names the edge of another document",
            &|| edges(&[], &[], &[(OTHER, WRITE)]),
            vec![],
        ),
    ];
    for (label, change, stamped) in rows {
        let ctx = at(TODAY).scoped_to(change());
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 2, "{label}: {reported:?}");
        let patched: Vec<&str> = reported
            .iter()
            .filter_map(|finding| match &finding.patch {
                Some(Patch::Half { id, .. }) => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(patched, stamped, "{label}");
    }
}

/// The digest of an edge leaves out the document that declares it, so a change
/// that carries that document alone names no file the digest covers. It stamps
/// nothing, and a drift of another file in an earlier change stays reported
/// (#2982). The edge line and a change that names the drifted file both stamp.
#[test]
fn a_change_to_the_declaring_document_does_not_name_its_own_target() {
    const BESIDE: &str = "governs-suspect/tool.sh";
    let root = scratch("own-target");
    write(&root, BESIDE, "echo one\n");
    let stamp = expected(&root, &[BESIDE]);
    let entries = vec![format!(
        "    - to: governs-suspect/**\n      verified_revision: {stamp}"
    )];
    document(&root, TODAY, &entries);
    let ran = run_in(&root, &at(TODAY), &mut Cache::disabled(), &taxonomy());
    assert_eq!(suspect(&ran).len(), 0, "the stamp over the file beside it");

    write(&root, BESIDE, "echo two\n");
    let current = expected(&root, &[BESIDE]);
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    let rows: [(&str, Change, bool); 3] = [
        ("the document alone", change(&[moved()]), false),
        (
            "the file beside it too",
            change(&[moved(), (BESIDE, Some("echo one\n".to_string()))]),
            true,
        ),
        (
            "the edge line",
            edges(&[], &[], &[(DOCUMENT, "governs-suspect/**")]),
            true,
        ),
    ];
    for (label, change, stamped) in rows {
        let ctx = at(TODAY).scoped_to(change);
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        let finding = reported[0];
        assert_eq!(finding.patch.is_some(), stamped, "{label}: {finding:?}");
        assert!(finding.message.contains(&current), "{label}: {finding:?}");
        assert!(
            finding.message.contains("the 1 regular file it covers"),
            "{label}: {finding:?}"
        );
        if label == "the document alone" {
            assert!(
                finding
                    .message
                    .contains("This change names no file it covers"),
                "{finding:?}"
            );
            assert!(
                finding
                    .remediation
                    .contains("this change carries no file the digest covers"),
                "{finding:?}"
            );
        }
    }
}

/// The classification of a suspect edge leaves out what its digest leaves out
/// (#2982): the declaring document is no touched file and no matched entry,
/// so its edit does not keep a white-space change from rebuilding the stamp.
/// A file that the edge does not reach is not a touched file either.
#[test]
fn the_touched_files_of_an_edge_leave_out_its_declaring_document() {
    const BESIDE: &str = "governs-suspect/tool.sh";
    const ELSEWHERE: &str = ".githooks/pre-commit";
    let root = scratch("own-touched");
    write(&root, BESIDE, "echo one\n");
    let entries = vec![format!(
        "    - to: governs-suspect/**\n      verified_revision: {}",
        expected(&root, &[BESIDE])
    )];
    document(&root, TODAY, &entries);
    write(&root, BESIDE, "echo one  \n");
    let ctx = at(TODAY)
        .scoped_to(change(&[
            (DOCUMENT, Some(yesterday("hooks", &entries))),
            (BESIDE, Some("echo one\n".to_string())),
            (ELSEWHERE, Some("exit 1\n".to_string())),
        ]))
        .reading(root.to_path_buf());
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
    assert_eq!(ran.classes.len(), 1, "{:?}", ran.classes);
    let classified = &ran.classes[0];
    assert_eq!(
        classified.touched,
        vec![(
            BESIDE.to_string(),
            headwater_check::spare::Class::WhiteSpace
        )]
    );
    assert_eq!(classified.matched, 1);
    assert!(
        classified.rebuilds && classified.white_space,
        "{classified:?}"
    );
}

/// An edge over its own document and a named pipe has no digest, because the
/// digest leaves the document out and no pipe is opened. The report names the
/// document it left out, because "names no regular file" alone is false of an
/// entry that reaches one (#2982). An entry that does not reach its own
/// document keeps the message of #1333.
#[cfg(unix)]
#[test]
fn an_edge_over_its_own_document_and_a_pipe_says_what_the_digest_leaves_out() {
    const PIPE: &str = "governs-suspect/pipe";
    let root = scratch("own-and-pipe");
    for (entry, own) in [
        ("    - governs-suspect/**".to_string(), true),
        (format!("    - [{DOCUMENT}, {PIPE}]"), true),
        (format!("    - {PIPE}"), false),
    ] {
        document(&root, TODAY, std::slice::from_ref(&entry));
        if !root.join(PIPE).exists() {
            let made = std::process::Command::new("mkfifo")
                .arg(root.join(PIPE))
                .status()
                .expect("mkfifo runs");
            assert!(made.success(), "the pipe is made");
        }
        let ran = run_in(&root, &at(TODAY), &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{entry}: {reported:?}");
        let message = &reported[0].message;
        assert!(reported[0].patch.is_none(), "{entry}: {reported:?}");
        assert_eq!(
            message
                .contains("names no regular file but this document, which the digest leaves out"),
            own,
            "{entry}: {message}"
        );
        assert_eq!(
            message.contains("names no regular file, only a named pipe"),
            !own,
            "{entry}: {message}"
        );
    }
}

/// The patch reads the change, so the change is in the cache key. A run whose
/// change re-verified the document is not served the patchless verdict a run
/// with no change stored, a second such run is served its own verdict from the
/// cache, and a run with no change after it is not served the patch.
#[test]
fn a_warm_cache_keys_the_patch_on_the_change() {
    let root = scratch("warm-change");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    let lib = named_lib(&root);
    write(&root, LIB, "refuse() { :; }\n");
    let re_verified = || {
        at(TODAY).scoped_to(change(&[
            (DOCUMENT, Some(yesterday("hooks", &entries))),
            lib(),
        ]))
    };
    // The same prior version of the document, with no target named.
    let unnamed = || at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))]));
    let unmoved = |verified: &[&str]| {
        at(TODAY).scoped_to(stated(
            &[(DOCUMENT, Some(text_of("hooks", TODAY, &entries))), lib()],
            verified,
        ))
    };
    for (label, ctx, fixable, served) in [
        ("no change, cold", at(TODAY), false, false),
        (
            "re-verified, after a run with none",
            re_verified(),
            true,
            false,
        ),
        ("re-verified, warm", re_verified(), true, true),
        (
            "no change, after a re-verified run",
            at(TODAY),
            false,
            false,
        ),
        // One prior version with and without the statement: the key holds
        // the statement, so neither run is served the other's verdict, and
        // a repeat of the unstated run is served its own (#1376).
        ("facet unmoved, cold", unmoved(&[]), false, false),
        (
            "same day, stated, after an unstated run",
            unmoved(&[DOCUMENT]),
            true,
            false,
        ),
        ("facet unmoved, warm", unmoved(&[]), false, true),
        // One prior version and one re-verification, with and without the
        // target named: the key holds the target, so the unnamed run is not
        // served the stamp the named run stored, and the other way round
        // (#1520). Each is then served its own verdict.
        ("target unnamed, after a named run", unnamed(), false, false),
        (
            "target named, after an unnamed run",
            re_verified(),
            true,
            true,
        ),
        ("target unnamed, warm", unnamed(), false, true),
    ] {
        let mut cache = Cache::at(&root, LOCK, "sha256:rules");
        let ran = run_in(&root, &ctx, &mut cache, &taxonomy());
        cache.write(&root).expect("the cache writes");
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(reported[0].patch.is_some(), fixable, "{label}");
        if served {
            assert!(cache.report().hits > 0, "{label}: {:?}", cache.report());
        }
    }
}

/// A wildcard entry names the pattern and how many regular files its digest
/// covers now,
/// and says the per-entry count is not recorded, because one digest over a
/// set says that the set moved and not how many members did.
#[test]
fn a_moved_wildcard_names_its_pattern_and_its_match_count() {
    let root = scratch("wildcard");
    let digest = expected(&root, &[".claude/hooks/lib.sh", ".claude/hooks/write.sh"]);
    document(
        &root,
        YESTERDAY,
        &[format!(
            "    - to: .claude/hooks/*.sh\n      verified_revision: \"{digest}\""
        )],
    );
    assert!(suspect(&cold(&root, TODAY)).is_empty());

    write(&root, ".claude/hooks/write.sh", "#!/bin/sh\n");
    let ran = cold(&root, TODAY);
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    let message = &reported[0].message;
    assert!(message.contains(".claude/hooks/*.sh"), "{message}");
    assert!(message.contains("2 regular files"), "{message}");
    assert!(message.contains("not recorded"), "{message}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A run with a change says which change moved the digest. Where an `added`
/// or a `prior` line names the entry, this change edited what the edge
/// reaches, and the remedy is a re-verification of the document. Where the
/// change names nothing the entry reaches, the digest moved in an earlier
/// change, and the remedy names `--verified-edge`, because a moved
/// `last_verified` would stamp nothing there (#1520). A run with no change
/// says neither, and keeps the remedy the named case gets.
#[test]
fn a_moved_digest_says_whether_this_change_names_the_entry() {
    let root = scratch("which-change");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    let lib = named_lib(&root);
    write(&root, LIB, "refuse() { :; }\n");
    let facet = "set its `last_verified` to today";
    let edge_line = "--verified-edge <this document> <this entry>";
    for (label, ctx, clause, route) in [
        ("no change", at(TODAY), None, facet),
        (
            "this change carries the entry",
            at(TODAY).scoped_to(change(&[lib()])),
            Some("This change names the entry"),
            facet,
        ),
        (
            "this change carries the entry and re-verifies the document",
            at(TODAY).scoped_to(change(&[
                (DOCUMENT, Some(yesterday("hooks", &entries))),
                lib(),
            ])),
            Some("This change names the entry"),
            facet,
        ),
        (
            "this change carries only the document",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
            Some("This change names no entry it reaches, so the digest moved in an earlier change"),
            edge_line,
        ),
        (
            "this change carries a file no edge reaches",
            at(TODAY).scoped_to(change(&[(".claude/notes.md", None)])),
            Some("so the digest moved in an earlier change"),
            edge_line,
        ),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        let message = &reported[0].message;
        match clause {
            Some(clause) => assert!(message.contains(clause), "{label}: {message}"),
            None => assert!(!message.contains("This change"), "{label}: {message}"),
        }
        let remedy = &reported[0].remediation;
        assert!(remedy.contains(route), "{label}: {remedy}");
        assert_ne!(
            remedy.contains(facet),
            remedy.contains(edge_line),
            "{label}: one route and not both: {remedy}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The qualifier reads the change, and the key holds the prior version of the
/// document and what the change states. So a run with no change after a run
/// whose change named nothing the entry reaches is not served the sentence
/// about an earlier change, and a repeat of that run is served its own.
#[test]
fn a_warm_cache_keys_the_qualifier_on_the_change() {
    let root = scratch("warm-which-change");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    write(&root, LIB, "refuse() { :; }\n");
    let elsewhere = || at(TODAY).scoped_to(change(&[(".claude/notes.md", None)]));
    for (label, ctx, qualified, served) in [
        ("a change elsewhere, cold", elsewhere(), true, false),
        ("no change, after it", at(TODAY), false, false),
        ("a change elsewhere, warm", elsewhere(), true, true),
        ("no change, warm", at(TODAY), false, true),
    ] {
        let mut cache = Cache::at(&root, LOCK, "sha256:rules");
        let ran = run_in(&root, &ctx, &mut cache, &taxonomy());
        cache.write(&root).expect("the cache writes");
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(
            reported[0].message.contains("This change"),
            qualified,
            "{label}: {}",
            reported[0].message
        );
        if served {
            assert!(cache.report().hits > 0, "{label}: {:?}", cache.report());
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A pattern entry's target is named by a path the pattern reaches, or by the
/// pattern as the entry writes it in a `verified` line. A path the pattern
/// does not reach names nothing (#1520).
#[test]
fn a_pattern_target_is_named_by_a_path_it_reaches() {
    const PATTERN: &str = ".claude/hooks/*.sh";
    const WRITE: &str = ".claude/hooks/write.sh";
    let root = scratch("named-pattern");
    let digest = expected(&root, &[LIB, WRITE]);
    let entries = vec![format!(
        "    - to: {PATTERN}\n      verified_revision: \"{digest}\""
    )];
    document(&root, TODAY, &entries);
    let write_before = std::fs::read_to_string(root.join(WRITE)).expect("the hook reads");
    write(&root, WRITE, "#!/bin/sh\n");
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    for (label, change, fixable) in [
        (
            "a matched path",
            change(&[moved(), (WRITE, Some(write_before.clone()))]),
            true,
        ),
        (
            "the pattern in a verified line",
            edges(&[], &[], &[(DOCUMENT, PATTERN)]),
            true,
        ),
        (
            "a path the pattern does not reach",
            change(&[moved(), (".claude/hooks/notes.txt", None)]),
            false,
        ),
        ("no target", change(&[moved()]), false),
    ] {
        let ctx = at(TODAY).scoped_to(change);
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(reported[0].patch.is_some(), fixable, "{label}");
    }

    // The entry spells the pattern with a leading `./`. A `verified` line
    // that names the normalized pattern names the edge too.
    let spelled = vec![format!(
        "    - to: ./{PATTERN}\n      verified_revision: \"{digest}\""
    )];
    document(&root, TODAY, &spelled);
    let ctx = at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, PATTERN)]));
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert!(reported[0].patch.is_some(), "the normalized pattern");
    let _ = std::fs::remove_dir_all(&root);
}

/// A file deleted from under a pattern target is a path the pattern matched,
/// and the change that deletes it carries it in a `prior` line. That names the
/// target, as an edit to a matched file does, though the pattern no longer
/// reaches the path. A `verified` line that names the deleted path names the
/// edge too. A path the pattern never matched names nothing (#1520).
#[test]
fn a_deleted_file_under_a_pattern_names_the_target() {
    const PATTERN: &str = ".claude/hooks/*.sh";
    let root = scratch("deleted-under-pattern");
    let digest = expected(&root, &[LIB, ".claude/hooks/write.sh"]);
    let entries = vec![format!(
        "    - to: {PATTERN}\n      verified_revision: \"{digest}\""
    )];
    document(&root, TODAY, &entries);
    let lib = named_lib(&root);
    std::fs::remove_file(root.join(LIB)).expect("the hook deletes");
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    for (label, change, fixable) in [
        (
            "the change deletes a matched file",
            change(&[moved(), lib()]),
            true,
        ),
        (
            "a verified line names the deleted file",
            edges(&[], &[], &[(DOCUMENT, LIB)]),
            true,
        ),
        (
            "a deleted file the pattern never matched",
            change(&[moved(), (".claude/notes.md", Some("x\n".to_string()))]),
            false,
        ),
        (
            "a verified line names a path the pattern never matched",
            edges(&[], &[], &[(DOCUMENT, ".claude/hooks/sub/lib.sh")]),
            false,
        ),
    ] {
        let ctx = at(TODAY).scoped_to(change);
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(reported[0].patch.is_some(), fixable, "{label}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A file renamed under a governed wildcard, with its bytes unchanged, moves
/// the digest, because the manifest the digest is taken over holds each
/// entry's path as well as its bytes (#1104). The new name keeps the sort
/// order (`lib.sh < main.sh < write.sh`), so a digest over bytes alone would
/// not move, and this case fails under exactly that mutation.
///
/// The recorded digest is the one the rule itself offers, not [`expected`]'s.
/// A resolver that dropped the paths would then still agree with itself
/// before the rename, and the case fails at the rename, which is the claim
/// it holds, rather than at a pinned constant.
#[test]
fn a_renamed_file_inside_a_governed_glob_goes_suspect_with_its_bytes_unchanged() {
    let root = scratch("rename");
    document(&root, TODAY, &["    - .claude/hooks/*.sh".to_string()]);
    let added = at(TODAY).scoped_to(change(&[(DOCUMENT, None)]));
    let first = run_in(&root, &added, &mut Cache::disabled(), &taxonomy());
    let offered = suspect(&first);
    assert_eq!(offered.len(), 1, "{offered:?}");
    let Some(Patch::Half { attributes, .. }) = &offered[0].patch else {
        panic!("no digest offered: {offered:?}");
    };
    let digest = attributes[0].1.clone();
    document(
        &root,
        YESTERDAY,
        &[format!(
            "    - to: .claude/hooks/*.sh\n      verified_revision: \"{digest}\""
        )],
    );
    assert!(suspect(&cold(&root, TODAY)).is_empty());

    std::fs::rename(
        root.join(".claude/hooks/lib.sh"),
        root.join(".claude/hooks/main.sh"),
    )
    .expect("the file renames");
    let ran = cold(&root, TODAY);
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(
        reported[0].severity,
        headwater_check::finding::Severity::Warn
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A list entry carries one digest over the union of what its members match,
/// so it goes suspect when any member's bytes move.
#[test]
fn a_list_entry_goes_suspect_when_one_member_moves() {
    let root = scratch("list");
    let digest = expected(
        &root,
        &[".githooks/pre-commit", ".githooks/merge-regenerate"],
    );
    document(
        &root,
        YESTERDAY,
        &[format!(
            "    - to: [.githooks/pre-commit, .githooks/merge-regenerate]\n      verified_revision: \"{digest}\""
        )],
    );
    assert!(suspect(&cold(&root, TODAY)).is_empty());

    write(&root, ".githooks/merge-regenerate", "#!/bin/sh\n");
    let reported = suspect(&cold(&root, TODAY)).len();
    assert_eq!(reported, 1);
    let _ = std::fs::remove_dir_all(&root);
}

/// A literal that names a directory gets no digest: reach under a directory
/// is the pattern language's to state, and a digest over one would be a walk
/// that the author did not write (HW-OBL-0104). So such an edge could never
/// go suspect, and the rule says so at `Info` and names `<literal>/**` as the
/// remedy, whether or not the entry records a revision and whenever its
/// document was verified. It offers no patch, because the remedy widens what
/// the edge reaches, and that is the author's decision.
///
/// A list member that names a directory is reported the same way (#1104). One
/// directory member leaves the whole list without a digest, so the list could
/// never go suspect either. The rule gives one finding per entry, and that
/// finding names every directory member and no member that is a file.
#[test]
fn a_directory_literal_is_reported_with_the_wildcard_as_its_remedy() {
    let none: &[&str] = &[];
    for (label, last_verified, entry, directories, files) in [
        (
            "directory-recorded",
            TODAY,
            "    - to: .githooks\n      verified_revision: \"sha256:0\"",
            &[".githooks"][..],
            none,
        ),
        (
            "directory-bare-old",
            YESTERDAY,
            "    - .githooks",
            &[".githooks"][..],
            none,
        ),
        (
            "directory-list-bare-old",
            YESTERDAY,
            "    - [.githooks, .claude/hooks/lib.sh]",
            &[".githooks"][..],
            &[".claude/hooks/lib.sh"][..],
        ),
        (
            "directory-list-recorded",
            TODAY,
            "    - to: [.githooks, .claude/hooks/lib.sh]\n      verified_revision: \"sha256:0\"",
            &[".githooks"][..],
            &[".claude/hooks/lib.sh"][..],
        ),
        (
            "directory-list-two",
            YESTERDAY,
            "    - [.githooks, .claude/hooks]",
            &[".githooks", ".claude/hooks"][..],
            none,
        ),
    ] {
        let root = scratch(label);
        document(&root, last_verified, &[entry.to_string()]);
        let ran = cold(&root, TODAY);
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(
            reported[0].severity,
            headwater_check::finding::Severity::Info,
            "{label}"
        );
        assert_eq!(reported[0].path, DOCUMENT, "{label}");
        let message = &reported[0].message;
        assert!(message.contains("directory"), "{label}: {message}");
        let remediation = &reported[0].remediation;
        for directory in directories {
            assert!(
                message.contains(&format!("`{directory}`")),
                "{label}: {message}"
            );
            assert!(
                remediation.contains(&format!("`{directory}/**`")),
                "{label}: {remediation}"
            );
        }
        for file in files {
            assert!(
                !message.contains(&format!("`{file}`")),
                "{label}: {message}"
            );
            assert!(
                !remediation.contains(&format!("`{file}/**`")),
                "{label}: {remediation}"
            );
        }
        assert!(reported[0].patch.is_none(), "{label}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// The wildcard the remedy names is one the rule reads: the same directory
/// written as `<literal>/**` carries a digest, and goes quiet once recorded.
#[test]
fn the_wildcard_remedy_carries_a_digest() {
    let root = scratch("directory-remedy");
    let hooks: Vec<&str> = HOOKS
        .iter()
        .map(|(path, _)| *path)
        .filter(|path| path.starts_with(".githooks/"))
        .collect();
    let digest = expected(&root, &hooks);
    document(
        &root,
        YESTERDAY,
        &[format!(
            "    - to: .githooks/**\n      verified_revision: \"{digest}\""
        )],
    );
    assert!(suspect(&cold(&root, TODAY)).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

/// A `verified` line decides the fix on its own, before the rule looks for a
/// freshness facet. A taxonomy that gives no facet the freshness role has no
/// facet to move, so the statement is the one way a change can state a
/// re-verification there. A change that moves `last_verified` states nothing
/// under it, and a run with no change stamps nothing (#1376).
#[test]
fn a_stated_re_verification_needs_no_freshness_facet() {
    let root = scratch("no-freshness");
    let entries = recorded(&root);
    document(&root, TODAY, &entries);
    let lib = named_lib(&root);
    write(&root, LIB, "refuse() { :; }\n");
    let unroled = taxonomy().replace(
        "  last_verified:\n    role: freshness\n",
        "  last_verified:\n",
    );
    assert_ne!(unroled, taxonomy(), "the role was removed");
    for (label, ctx, fixable) in [
        (
            "stated",
            at(TODAY).scoped_to(stated(&[lib()], &[DOCUMENT])),
            true,
        ),
        (
            "stated, target unnamed",
            at(TODAY).scoped_to(stated(&[], &[DOCUMENT])),
            false,
        ),
        // A `verified` line that names the edge needs no facet either (#1520).
        (
            "edge stated",
            at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, LIB)])),
            true,
        ),
        (
            "facet moved",
            at(TODAY).scoped_to(change(&[(DOCUMENT, Some(yesterday("hooks", &entries)))])),
            false,
        ),
        ("no change", at(TODAY), false),
    ] {
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &unroled);
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert_eq!(reported[0].patch.is_some(), fixable, "{label}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A relation that does not declare `verified_revision` is offered no fix and
/// no advisory on an unrecorded edge, because [the taxonomy model](../../../../docs/spec/taxonomy-model.md) makes an attribute the
/// relation does not declare a finding, and a fix must not write one.
#[test]
fn no_fix_is_offered_where_the_relation_does_not_declare_the_attribute() {
    let root = scratch("undeclared");
    document(&root, TODAY, &["    - .githooks/pre-commit".to_string()]);
    let undeclared = taxonomy().replace(
        "    attributes:\n      verified_revision: {type: string, owner: edge}\n      verified_as: {type: string, owner: edge}\n",
        "",
    );
    assert_ne!(undeclared, taxonomy(), "the declaration was removed");
    let ran = run_under(&root, TODAY, &mut Cache::disabled(), &undeclared);
    assert!(suspect(&ran).is_empty(), "{:?}", suspect(&ran));
    let _ = std::fs::remove_dir_all(&root);
}

/// An edge that carries a digest goes suspect when its target moves, though
/// its relation no longer declares `verified_revision`. A change that states
/// the edge was re-read still gets no patch, because the patch would write an
/// attribute the relation does not declare (#1520).
#[test]
fn a_stated_edge_gets_no_patch_where_the_relation_does_not_declare_the_attribute() {
    let root = scratch("undeclared-stated");
    let entries: Vec<String> = recorded(&root)
        .into_iter()
        .filter(|entry| entry.contains(LIB))
        .collect();
    assert_eq!(entries.len(), 1);
    document(&root, TODAY, &entries);
    let lib_before = std::fs::read_to_string(root.join(LIB)).expect("the hook reads");
    write(&root, LIB, "refuse() { :; }\n");
    let undeclared = taxonomy().replace(
        "    attributes:\n      verified_revision: {type: string, owner: edge}\n      verified_as: {type: string, owner: edge}\n",
        "",
    );
    assert_ne!(undeclared, taxonomy(), "the declaration was removed");
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    let rows: [(&str, &dyn Fn() -> Change); 2] = [
        ("a re-verified document names the target", &|| {
            change(&[moved(), (LIB, Some(lib_before.clone()))])
        }),
        ("a verified line names the edge", &|| {
            edges(&[], &[], &[(DOCUMENT, LIB)])
        }),
    ];
    for (label, change) in rows {
        let ctx = at(TODAY).scoped_to(change());
        let declared = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let reported = suspect(&declared);
        assert_eq!(reported.len(), 1, "{label}, declared: {reported:?}");
        assert!(
            reported[0].patch.is_some(),
            "{label}: the row states the edge"
        );
        assert!(
            !reported[0].remediation.contains(UNDECLARED),
            "{label}: {}",
            reported[0].remediation
        );
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &undeclared);
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{label}: {reported:?}");
        assert!(
            reported[0].patch.is_none(),
            "{label}: {:?}",
            reported[0].patch
        );
        // #1674: the verb said only that no finding carried a patch, so the
        // remedy says why, and names no `--fix` that would write nothing.
        assert!(
            reported[0]
                .remediation
                .contains(&format!("`governs`{UNDECLARED}")),
            "{label}: {}",
            reported[0].remediation
        );
        assert!(
            !reported[0]
                .remediation
                .contains("run `headwater check --fix`"),
            "{label}: {}",
            reported[0].remediation
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// The clause of a remedy that says why `--fix` writes no stamp onto an edge
/// whose relation declares no `verified_revision` (#1674).
const UNDECLARED: &str =
    " declares no `verified_revision`, so `headwater check --fix` cannot write it here";

/// An unrecorded edge that a `verified` line names, under a relation that
/// declares no `verified_revision`. The line asks for a stamp, and `--fix`
/// cannot write one, so the edge gets an `Info` finding that says why and
/// carries no patch (#1674). The same edge under the declared relation is the
/// control: it carries the patch. A re-verified document alone asks for no
/// stamp on this edge, so it stays silent under the undeclared relation.
#[test]
fn an_unrecorded_edge_a_verified_line_names_says_why_no_stamp_is_written() {
    let root = scratch("undeclared-unrecorded");
    document(&root, TODAY, &[format!("    - {LIB}")]);
    let undeclared = taxonomy().replace(
        "    attributes:\n      verified_revision: {type: string, owner: edge}\n      verified_as: {type: string, owner: edge}\n",
        "",
    );
    assert_ne!(undeclared, taxonomy(), "the declaration was removed");
    let line = at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, LIB)]));
    let declared = run_in(&root, &line, &mut Cache::disabled(), &taxonomy());
    let reported = suspect(&declared);
    assert_eq!(reported.len(), 1, "declared: {reported:?}");
    assert!(reported[0].patch.is_some(), "declared: the line states it");
    let ran = run_in(&root, &line, &mut Cache::disabled(), &undeclared);
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(
        reported[0].severity,
        headwater_check::finding::Severity::Info
    );
    assert!(reported[0].patch.is_none(), "{:?}", reported[0].patch);
    assert!(
        reported[0]
            .remediation
            .contains(&format!("`governs`{UNDECLARED}")),
        "{}",
        reported[0].remediation
    );
    let document_only = at(TODAY).scoped_to(stated(&[], &[DOCUMENT]));
    let ran = run_in(&root, &document_only, &mut Cache::disabled(), &undeclared);
    assert!(suspect(&ran).is_empty(), "{:?}", suspect(&ran));
}

/// The decisive fixture for #1631, inverted by #2016. `headwater check --fix`
/// wrote a stamp through a splice that matched an entry by one scalar `to`,
/// so an entry whose target is a list got no patch, and #1631 made its remedy
/// name the hand edit. The splice now matches an entry by its member
/// sequence. So the list entry carries a patch on the two rows whose change
/// states the edge, and none on the row with no change. Its remedy names
/// `--fix` on every row, because the remedy follows whether `--fix` can write
/// the entry and not whether this run stamped it. The single entry onto
/// [`LIB`] is the control: it keeps the `--fix` remedy on every row.
#[test]
fn a_list_target_is_told_that_fix_will_stamp_it() {
    const MEMBER: &str = ".githooks/merge-regenerate";
    const LIST: &str = "[.githooks/pre-commit, .githooks/merge-regenerate]";
    let root = scratch("list-remedy");
    let digest = expected(&root, &[".githooks/pre-commit", MEMBER]);
    let mut entries = vec![format!(
        "    - to: {LIST}\n      verified_revision: \"{digest}\""
    )];
    entries.extend(
        recorded(&root)
            .into_iter()
            .filter(|entry| entry.contains(LIB)),
    );
    assert_eq!(entries.len(), 2);
    document(&root, TODAY, &entries);
    let member_before = std::fs::read_to_string(root.join(MEMBER)).expect("the hook reads");
    write(&root, MEMBER, "#!/bin/sh\n");
    write(&root, LIB, "refuse() { :; }\n");
    let now = expected(&root, &[".githooks/pre-commit", MEMBER]);
    assert_ne!(now, digest, "the member moved");
    let lib_now = expected(&root, &[LIB]);
    let moved = || (DOCUMENT, Some(yesterday("hooks", &entries)));
    // A row with no change runs over the whole corpus, unscoped. The flag
    // says whether the row states the list edge, and so whether the list
    // entry carries a patch.
    type Scoped<'a> = (&'a str, Option<&'a dyn Fn() -> Change>, bool);
    let rows: [Scoped<'_>; 3] = [
        (
            "a verified line names the list by a member path",
            Some(&|| edges(&[], &[], &[(DOCUMENT, MEMBER), (DOCUMENT, LIB)])),
            true,
        ),
        (
            "the facet moved and the change carries the moved member",
            Some(&|| change(&[moved(), (MEMBER, Some(member_before.clone()))])),
            true,
        ),
        ("no change at all", None, false),
    ];
    for (label, change, stamps) in rows {
        let ctx = match change {
            Some(change) => at(TODAY).scoped_to(change()),
            None => at(TODAY),
        };
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        // The member path reaches the list through its `raw_targets`, so the
        // pair names an edge and is not reported as one that names none.
        if let Some(scoped) = &ran.change {
            assert!(scoped.unstated.is_empty(), "{label}: {:?}", scoped.unstated);
        }
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 2, "{label}: {reported:?}");
        let list = reported
            .iter()
            .find(|finding| finding.message.contains(".githooks/pre-commit"))
            .unwrap_or_else(|| panic!("{label}: the list entry is reported"));
        assert_eq!(
            list.severity,
            headwater_check::finding::Severity::Warn,
            "{label}"
        );
        match (&list.patch, stamps) {
            (
                Some(Patch::Half {
                    members,
                    attributes,
                    ..
                }),
                true,
            ) => {
                // The members as the author wrote them, in the author's
                // order, which the splice matches the entry by.
                assert_eq!(
                    members.as_deref(),
                    Some(&[".githooks/pre-commit".to_string(), MEMBER.to_string()][..]),
                    "{label}"
                );
                assert_eq!(
                    attributes,
                    &vec![("verified_revision".to_string(), now.clone())],
                    "{label}"
                );
            }
            (None, false) => {}
            (patch, _) => panic!("{label}: {patch:?}"),
        }
        assert!(
            list.remediation.contains("headwater check --fix"),
            "{label}: {}",
            list.remediation
        );
        assert!(
            !list.remediation.contains("by hand"),
            "{label}: {}",
            list.remediation
        );
        assert!(
            list.remediation
                .contains(&format!("verified_revision: {now}")),
            "{label}: {}",
            list.remediation
        );
        let single = reported
            .iter()
            .find(|finding| !finding.message.contains(".githooks/pre-commit"))
            .unwrap_or_else(|| panic!("{label}: the single entry is reported"));
        assert!(
            single.remediation.contains("--fix"),
            "{label}: {}",
            single.remediation
        );
        assert!(
            single
                .remediation
                .contains(&format!("verified_revision: {lib_now}")),
            "{label}: {}",
            single.remediation
        );
    }
    // A warm cache replays the list patch with its members, so `--fix` on a
    // warm run writes what a cold run would (#2016).
    let line = || at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, MEMBER)]));
    let list_patch = |ran: &Run| {
        suspect(ran)
            .into_iter()
            .find(|finding| finding.message.contains(".githooks/pre-commit"))
            .and_then(|finding| finding.patch.clone())
    };
    let cold = list_patch(&run_in(&root, &line(), &mut Cache::disabled(), &taxonomy()));
    assert!(cold.is_some(), "the line states the list edge");
    for pass in ["filling", "warm"] {
        let mut cache = Cache::at(&root, LOCK, "sha256:rules");
        let ran = run_in(&root, &line(), &mut cache, &taxonomy());
        cache.write(&root).expect("the cache writes");
        if pass == "warm" {
            assert!(cache.report().hits > 0, "{pass}: {:?}", cache.report());
        }
        assert_eq!(list_patch(&ran), cold, "{pass}");
    }
}

/// [`edges`] with no other line, bound by `holds` rather than by a corpus
/// that holds every path, so that a pair whose document no row holds can be
/// built.
fn pairs(edges: &[(&str, &str)], holds: impl Fn(&str) -> bool) -> Change {
    let mut manifest = String::from("headwater change 1\n");
    for (document, target) in edges {
        manifest.push_str(&format!("verified\t{document}\t{target}\n"));
    }
    Unbound::read(&manifest, |_: &Path| {
        Err(std::io::Error::from(std::io::ErrorKind::NotFound))
    })
    .expect("the manifest reads")
    .bind(holds)
}

/// The second half of #1631. A `verified\t<document>\t<target>` line that
/// names no edge of its document stamps nothing, and before the fix the
/// report said so nowhere: a target the document does not govern was counted
/// as a re-read, and a reversed pair left only its first path in the list of
/// unmatched paths. Each such pair is now listed whole.
#[test]
fn a_verified_pair_that_names_no_edge_is_listed_as_the_pair() {
    let root = scratch("unstated-pair");
    let entries: Vec<String> = recorded(&root)
        .into_iter()
        .filter(|entry| entry.contains(LIB))
        .collect();
    document(&root, TODAY, &entries);
    let typo = (DOCUMENT, "nope.sh");
    let reversed = (LIB, DOCUMENT);
    let owned = |pair: (&str, &str)| (pair.0.to_string(), pair.1.to_string());
    // In the order the change holds its pairs, which sorts them.
    let listed = vec![owned(reversed), owned(typo)];
    // The last column is the count of documents that a `verified` line names
    // and a row holds (#1674). A pair that names no edge still counts its
    // document, so the line that states the count says it counts the
    // documents a line names, whether or not the line names an edge, and the
    // list below it names each pair that stamped nothing.
    type Expect<'a> = (
        &'a str,
        &'a dyn Fn() -> Change,
        Vec<(String, String)>,
        Vec<&'a str>,
        usize,
    );
    let rows: [Expect<'_>; 5] = [
        (
            "a target that another document governs",
            &|| edges(&[], &[], &[(OTHER, LIB)]),
            vec![owned((OTHER, LIB))],
            vec![],
            1,
        ),
        (
            "both pairs, every path held",
            &|| edges(&[], &[], &[typo, reversed]),
            listed.clone(),
            vec![],
            2,
        ),
        (
            "both pairs, the reversed document held by no row",
            &|| pairs(&[typo, reversed], |path| path != LIB),
            listed.clone(),
            vec![LIB],
            1,
        ),
        (
            "a pair that names a real edge",
            &|| edges(&[], &[], &[(DOCUMENT, LIB)]),
            vec![],
            vec![],
            1,
        ),
        (
            "a real edge beside a typo",
            &|| edges(&[], &[], &[(DOCUMENT, LIB), typo]),
            vec![owned(typo)],
            vec![],
            1,
        ),
    ];
    for (label, change, unstated, unmatched, verified) in rows {
        let ctx = at(TODAY).scoped_to(change());
        let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
        let scoped = ran.change.as_ref().expect("the run is scoped");
        assert_eq!(scoped.unstated, unstated, "{label}");
        assert_eq!(scoped.unmatched, unmatched, "{label}");
        assert_eq!(scoped.named.verified, verified, "{label}");
        let text = scoped.render();
        assert!(
            text.contains(&format!(
                "{verified:5} named by a `verified` line, whether or not the line names an edge"
            )),
            "{label}: {text}"
        );
        assert!(!text.contains("stated as re-read"), "{label}: {text}");
        for (document, target) in &unstated {
            assert!(
                text.contains(&format!("{document} -> {target}")),
                "{label}: {text}"
            );
        }
        assert_eq!(
            text.contains("named no edge of their document"),
            !unstated.is_empty(),
            "{label}: {text}"
        );
    }
}

/// The two entries the baseline cases declare: a scalar and a bare list.
fn baseline_entries() -> Vec<String> {
    vec![
        "    - .githooks/pre-commit".to_string(),
        "    - [.claude/hooks/write.sh, .claude/hooks/lib.sh]".to_string(),
    ]
}

/// The attributes a patch writes, or a panic that names the case.
fn written<'f>(
    label: &str,
    finding: &'f headwater_check::finding::Finding,
) -> &'f [(String, String)] {
    match &finding.patch {
        Some(Patch::Half { attributes, .. }) => attributes,
        other => panic!("{label}: a patch: {other:?}"),
    }
}

/// `--baseline` with no change offers each unrecorded edge, a list included,
/// a stamp marked `verified_as: baseline`, at `Info`. The same tree with no
/// baseline statement stays silent, as
/// [`an_unrecorded_entry_the_change_did_not_re_verify_is_silent`] holds
/// (#2016).
#[test]
fn a_baseline_run_offers_a_marked_stamp_on_each_unrecorded_entry() {
    let root = scratch("baseline-offers");
    document(&root, TODAY, &baseline_entries());
    let plain = run_in(&root, &at(TODAY), &mut Cache::disabled(), &taxonomy());
    assert!(suspect(&plain).is_empty(), "{:?}", suspect(&plain));

    let ran = run_in(
        &root,
        &at(TODAY).with_baseline(true),
        &mut Cache::disabled(),
        &taxonomy(),
    );
    let mut reported = suspect(&ran);
    reported.sort_by_key(|finding| finding.line);
    assert_eq!(reported.len(), 2, "{reported:?}");
    let scalar = expected(&root, &[".githooks/pre-commit"]);
    let list = expected(&root, &[".claude/hooks/write.sh", ".claude/hooks/lib.sh"]);
    for (finding, digest) in reported.iter().zip([&scalar, &list]) {
        assert_eq!(finding.severity, headwater_check::finding::Severity::Info);
        assert!(finding.message.contains("baseline"), "{}", finding.message);
        assert!(
            finding.remediation.contains("--baseline"),
            "{}",
            finding.remediation
        );
        assert_eq!(
            written("baseline", finding),
            &[
                ("verified_revision".to_string(), digest.clone()),
                ("verified_as".to_string(), "baseline".to_string()),
            ]
        );
    }
    match &reported[1].patch {
        Some(Patch::Half { members, .. }) => assert_eq!(
            members.as_deref(),
            Some(
                &[
                    ".claude/hooks/write.sh".to_string(),
                    ".claude/hooks/lib.sh".to_string()
                ][..]
            )
        ),
        other => panic!("a list patch: {other:?}"),
    }
}

/// With `--baseline` and a change together, the edge the change states was
/// re-read takes the reading stamp, with no marker, and only the other
/// unrecorded edge takes the baseline (#2016).
#[test]
fn a_baseline_run_stamps_a_stated_edge_as_a_reading() {
    let root = scratch("baseline-stated");
    document(&root, TODAY, &baseline_entries());
    let ctx = at(TODAY)
        .scoped_to(edges(&[], &[], &[(DOCUMENT, ".githooks/pre-commit")]))
        .with_baseline(true);
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
    let mut reported = suspect(&ran);
    reported.sort_by_key(|finding| finding.line);
    assert_eq!(reported.len(), 2, "{reported:?}");
    assert_eq!(
        written("stated", reported[0]),
        &[(
            "verified_revision".to_string(),
            expected(&root, &[".githooks/pre-commit"])
        )]
    );
    assert_eq!(
        written("unstated", reported[1]).last(),
        Some(&("verified_as".to_string(), "baseline".to_string()))
    );
}

/// Where the relation declares `verified_revision` and not `verified_as`,
/// `--baseline` offers no patch, and the finding says the marker is not
/// declared. Where it declares neither, the edge keeps its silence (#2016).
#[test]
fn a_baseline_run_names_an_undeclared_marker() {
    let root = scratch("baseline-unmarked");
    document(&root, TODAY, &["    - .githooks/pre-commit".to_string()]);
    let unmarked = taxonomy().replace("      verified_as: {type: string, owner: edge}\n", "");
    assert_ne!(unmarked, taxonomy(), "the marker was removed");
    let ctx = at(TODAY).with_baseline(true);
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &unmarked);
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(reported[0].patch, None);
    assert!(
        reported[0]
            .remediation
            .contains("`governs` declares no `verified_as`"),
        "{}",
        reported[0].remediation
    );
    let neither = unmarked.replace(
        "    attributes:\n      verified_revision: {type: string, owner: edge}\n",
        "",
    );
    assert_ne!(neither, unmarked, "the digest was removed");
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &neither);
    assert!(suspect(&ran).is_empty(), "{:?}", suspect(&ran));
}

/// A moved digest on an edge stamped as a baseline says the recorded digest
/// was a baseline. One stamped as a reading does not, and neither does one
/// whose `verified_as` holds another value, because only `baseline` is the
/// marker (#2016).
#[test]
fn a_moved_digest_on_a_baseline_stamp_names_the_baseline() {
    let root = scratch("baseline-moved");
    let digest = expected(&root, &[LIB]);
    for (marker, says) in [
        ("\n      verified_as: baseline", true),
        ("", false),
        ("\n      verified_as: reading", false),
    ] {
        let entry = format!("    - to: {LIB}\n      verified_revision: \"{digest}\"{marker}");
        document(&root, TODAY, &[entry]);
        write(&root, LIB, "refuse() { :; }\n");
        let ran = cold(&root, TODAY);
        let reported = suspect(&ran);
        assert_eq!(reported.len(), 1, "{reported:?}");
        assert_eq!(
            reported[0].severity,
            headwater_check::finding::Severity::Warn
        );
        assert_eq!(
            reported[0].message.contains("is a baseline"),
            says,
            "{}",
            reported[0].message
        );
        write(&root, LIB, HOOKS[3].1);
    }
}

/// A reading stamp over an edge stamped as a baseline leaves `verified_as`
/// out of the patch, so the edge loses the marker (#2016).
#[test]
fn a_reading_stamp_over_a_baseline_drops_the_marker() {
    let root = scratch("baseline-reread");
    let digest = expected(&root, &[LIB]);
    let entry = format!(
        "    - to: {LIB}\n      verified_revision: \"{digest}\"\n      verified_as: baseline"
    );
    document(&root, TODAY, &[entry]);
    write(&root, LIB, "refuse() { :; }\n");
    let ctx = at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, LIB)]));
    let ran = run_in(&root, &ctx, &mut Cache::disabled(), &taxonomy());
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(
        written("reread", reported[0]),
        &[("verified_revision".to_string(), expected(&root, &[LIB]))]
    );
}

/// A stated re-reading of an edge stamped as a baseline drops the marker when
/// the target did not move too: a `verified\t<document>\t<target>` line yields
/// one `Info` patch that writes `verified_revision` and no `verified_as`. No
/// change, or a change that re-verifies the document and names no target,
/// yields nothing, and neither does a reading stamp at an unmoved digest
/// (#2076).
#[test]
fn a_reading_of_an_unmoved_baseline_drops_the_marker() {
    let root = scratch("baseline-unmoved");
    let digest = expected(&root, &[LIB]);
    let marked = format!(
        "    - to: {LIB}\n      verified_revision: \"{digest}\"\n      verified_as: baseline"
    );
    document(&root, TODAY, &[marked]);
    let edge = at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, LIB)]));
    let ran = run_in(&root, &edge, &mut Cache::disabled(), &taxonomy());
    let reported = suspect(&ran);
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(
        reported[0].severity,
        headwater_check::finding::Severity::Info
    );
    assert_eq!(
        written("unmoved", reported[0]),
        &[("verified_revision".to_string(), digest.clone())]
    );

    let silent = cold(&root, TODAY);
    assert!(suspect(&silent).is_empty(), "{:?}", suspect(&silent));
    let document_only = at(TODAY).scoped_to(stated(&[], &[DOCUMENT]));
    let ran = run_in(&root, &document_only, &mut Cache::disabled(), &taxonomy());
    assert!(suspect(&ran).is_empty(), "{:?}", suspect(&ran));

    let read = format!("    - to: {LIB}\n      verified_revision: \"{digest}\"");
    document(&root, TODAY, &[read]);
    let ran = run_in(&root, &edge, &mut Cache::disabled(), &taxonomy());
    assert!(suspect(&ran).is_empty(), "{:?}", suspect(&ran));
}

/// A warm cache does not serve a stated re-reading of an unmoved baseline edge
/// the verdict of a run that stated none over the same tree (#2076).
#[test]
fn a_warm_cache_keys_the_unmoved_reread_on_the_statement() {
    let root = scratch("baseline-unmoved-warm");
    let digest = expected(&root, &[LIB]);
    let marked = format!(
        "    - to: {LIB}\n      verified_revision: \"{digest}\"\n      verified_as: baseline"
    );
    document(&root, TODAY, &[marked]);
    for (label, stated_edge, reported) in [
        ("no statement, cold", false, 0),
        ("statement, after a plain run", true, 1),
        ("no statement, after a statement", false, 0),
        ("statement, warm", true, 1),
    ] {
        let mut cache = Cache::at(&root, LOCK, "sha256:rules");
        let ctx = if stated_edge {
            at(TODAY).scoped_to(edges(&[], &[], &[(DOCUMENT, LIB)]))
        } else {
            at(TODAY)
        };
        let ran = run_in(&root, &ctx, &mut cache, &taxonomy());
        cache.write(&root).expect("the cache writes");
        let found = suspect(&ran);
        assert_eq!(found.len(), reported, "{label}: {found:?}");
        assert!(
            found.iter().all(|finding| finding.patch.is_some()),
            "{label}"
        );
    }
}

/// A warm cache does not serve a run with `--baseline` the verdict of a run
/// without it over the same tree, nor the other way round (#2016).
#[test]
fn a_warm_cache_keys_the_patch_on_the_baseline() {
    let root = scratch("baseline-warm");
    document(&root, TODAY, &["    - .githooks/pre-commit".to_string()]);
    for (label, baseline, reported) in [
        ("plain, cold", false, 0),
        ("baseline, after a plain run", true, 1),
        ("plain, after a baseline run", false, 0),
        ("baseline, warm", true, 1),
    ] {
        let mut cache = Cache::at(&root, LOCK, "sha256:rules");
        let ran = run_in(
            &root,
            &at(TODAY).with_baseline(baseline),
            &mut cache,
            &taxonomy(),
        );
        cache.write(&root).expect("the cache writes");
        let found = suspect(&ran);
        assert_eq!(found.len(), reported, "{label}: {found:?}");
        assert!(
            found.iter().all(|finding| finding.patch.is_some()),
            "{label}"
        );
    }
}

/// A document with a blank or a null `id` is named by its path (#2910).
#[test]
fn a_suspect_edge_of_a_document_with_a_blank_id_names_its_path() {
    let root = scratch("blank-id");
    for id in [" \"\"", "", " ~"] {
        let entry = format!(
            "    - to: .githooks/pre-commit\n      verified_revision: \"sha256:{}\"",
            "0".repeat(64)
        );
        let text =
            text_of("hooks", TODAY, &[entry]).replace("id: GS-FIX-hooks", &format!("id:{id}"));
        write(&root, DOCUMENT, &text);
        let run = cold(&root, TODAY);
        let reported = suspect(&run);
        assert_eq!(reported.len(), 1, "{id}: {reported:?}");
        assert!(
            reported[0].message.starts_with(&format!(
                "`{DOCUMENT}` declares `governs: .githooks/pre-commit`"
            )),
            "{id}: {}",
            reported[0].message
        );
    }
}
