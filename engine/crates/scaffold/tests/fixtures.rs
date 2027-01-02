// SPDX-License-Identifier: Apache-2.0
//! The scaffolder's conformance fixtures.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! names the scaffolder a correctness root, and it states what one owes: "Each
//! component therefore owes its own conformance fixtures, in the same spirit as
//! 'a check without a failing fixture does not ship'." This file is the
//! instrument, and it has three parts.
//!
//! **The transcript.** Every case over the fixture corpus, recorded whole:
//! what each run proposed, where every value came from, and the sentence of
//! every refusal. A recorded transcript rather than an assertion per case,
//! because the thing under test is what the scaffolder *decides*, and a new
//! branch must not be able to arrive with no record at all.
//!
//! **The pipeline.** The claim the issue is about, tested rather than argued:
//! scaffold into a copy of the fixture corpus, then run the check layer over
//! the result and record every finding. A scaffolder whose output does not pass
//! the engine's own checks is the defect the root exists to prevent, and this
//! is where that would show.
//!
//! **The grammar.** What the minter writes, `identifier.pattern.not_met`
//! admits. It runs over every scheme of the fixture taxonomy and over every
//! scheme of this repository's committed lock, so a scheme added to either
//! reaches it with no edit here.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-scaffold --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change.

use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::shape::Shape;
use headwater_check::Date;
use headwater_graph::anchors::{CommentScan, Resolvers};
use headwater_graph::declarations::Declarations;
use headwater_graph::index::Index;
use headwater_graph::Config;
use headwater_meta::identifier::Template;
use headwater_scaffold::{propose, write, Place, Plan, Refusal, Request, Sources};
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// The date every recorded run is taken at. [The check layer](../../../../docs/spec/check-layer.md) makes the clock an injected
/// value, and a fixture that read today's date would rewrite itself nightly.
const PINNED: &str = "2026-08-14";

fn pinned() -> Date {
    Date::parse(PINNED).expect("the pinned date")
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

fn compare(recorded: &Path, actual: &str) {
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(recorded, actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(recorded).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            recorded.display()
        )
    });
    assert_eq!(
        expected,
        actual,
        "\nthe scaffolder no longer matches {}",
        recorded.display()
    );
}

fn load_map(path: &Path) -> Mapping {
    let source =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    headwater_yaml::load(&source)
        .unwrap_or_else(|errors| panic!("{}: {:?}", path.display(), errors))
        .value
        .as_map()
        .unwrap_or_else(|| panic!("{} is not a mapping", path.display()))
        .clone()
}

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(std::path::PathBuf);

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

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Everything a scaffolder reads, over one tree.
struct Loaded {
    resolved: Mapping,
    shape: Shape,
    shelves: Taxonomy,
    relations: Declarations,
    census: Census,
    index: Index,
    config: Config,
    /// No store under the fixture tree, so this is empty. Held rather than made
    /// at the point of use, because `sources` returns a borrow of it.
    claims: headwater_check::claim::Claims,
    /// The resolvers `headwater check` would build over this tree: the source
    /// tree, and `comment-scan` where an anchor kind names it with a pattern.
    resolvers: Resolvers,
    /// The tree the resolvers read.
    root: std::path::PathBuf,
    /// The corpus roots the census walked, which `propose` holds a placed
    /// path to (#2253).
    roots: Vec<String>,
}

impl Loaded {
    fn over(root: &Path, corpus_root: &str, taxonomy: &Path) -> Self {
        Self::resolved(root, &[corpus_root], load_map(taxonomy))
    }

    /// The corpus under each of `roots`, as a monorepo declares it.
    fn over_roots(root: &Path, roots: &[&str], taxonomy: &Path) -> Self {
        Self::resolved(root, roots, load_map(taxonomy))
    }

    fn resolved(root: &Path, roots: &[&str], resolved: Mapping) -> Self {
        let shelves = Taxonomy::read(&resolved).expect("the shelves read");
        let relations = Declarations::read(&resolved).expect("the relations read");
        let shape = Shape::read(&resolved).expect("the shape reads");
        let corpus = Corpus::rooted(root.to_path_buf(), roots);
        let census = census::take(&corpus, &shelves);
        let config = Config::default();
        let index = Index::build(&census, &config);
        let mut resolvers = Resolvers::over(&corpus);
        if let Some(pattern) = relations
            .anchors
            .iter()
            .find(|anchor| anchor.resolver == "comment-scan")
            .and_then(|anchor| anchor.pattern.clone())
        {
            resolvers = resolvers
                .with(Box::new(CommentScan::new(
                    root,
                    pattern,
                    CommentScan::claimed(root),
                )))
                .expect("one resolver of each name");
        }
        if relations
            .anchors
            .iter()
            .any(|anchor| anchor.resolver == "every-string")
        {
            resolvers = resolvers
                .with(Box::new(EveryString))
                .expect("one resolver of each name");
        }
        if relations
            .anchors
            .iter()
            .any(|anchor| anchor.resolver == "later-only")
        {
            resolvers = resolvers
                .with(Box::new(LaterOnly))
                .expect("one resolver of each name");
        }
        Loaded {
            resolved,
            shape,
            shelves,
            relations,
            census,
            index,
            config,
            claims: headwater_check::claim::Claims::at(root),
            resolvers,
            root: root.to_path_buf(),
            roots: roots.iter().map(|root| root.to_string()).collect(),
        }
    }

    fn sources(&self) -> Sources<'_> {
        Sources {
            resolved: &self.resolved,
            shape: &self.shape,
            shelves: &self.shelves,
            relations: &self.relations,
            census: &self.census,
            index: &self.index,
            config: &self.config,
            claims: &self.claims,
            refs: None,
            resolvers: &self.resolvers,
            root: &self.root,
            roots: &self.roots,
            overlay: None,
        }
    }
}

/// A resolver that claims every string as itself and reads no citation.
///
/// It stands in for an adopter's resolver whose namespace overlaps the source
/// tree, so that a path two anchor kinds both claim reaches the verb. The check
/// refuses such a target as having two identities, and so must the verb.
struct EveryString;

impl headwater_graph::anchors::Resolver for EveryString {
    fn name(&self) -> &str {
        "every-string"
    }

    fn resolve(&self, raw: &str) -> headwater_graph::anchors::Binding {
        headwater_graph::anchors::Binding::Resolved {
            normalized: raw.to_string(),
            matched: vec![raw.to_string()],
            excluded_by: None,
            revision: headwater_graph::anchors::Revision::known(None),
        }
    }
}

/// A resolver that claims nothing now and claims a string once it is cited.
///
/// It stands in for an adopter's resolver, other than `comment-scan`, that
/// reads a mark of the asserter. Once cited, it withholds a Rust file, which
/// `bind` counts as a claim, and it resolves every other file. So the verb's
/// count of a withheld claim has a case, and so does the `#` test, which is
/// for `comment-scan` alone (#1629).
struct LaterOnly;

impl headwater_graph::anchors::Resolver for LaterOnly {
    fn name(&self) -> &str {
        "later-only"
    }

    fn resolve(&self, raw: &str) -> headwater_graph::anchors::Binding {
        headwater_graph::anchors::Binding::Unresolved(format!("nothing cites `{raw}` yet"))
    }

    fn resolve_once_cited(&self, raw: &str, _asserter: &str) -> headwater_graph::anchors::Binding {
        match raw.ends_with(".rs") {
            true => headwater_graph::anchors::Binding::Withheld {
                profile: "fixture".to_string(),
            },
            false => headwater_graph::anchors::Resolver::resolve(&EveryString, raw),
        }
    }
}

/// One case of the transcript.
struct Case {
    kind: &'static str,
    title: &'static str,
    /// What the caller stated with `--summary`, absent when the case does not
    /// pass the flag.
    summary: Option<&'static str>,
    relates: Vec<(String, String)>,
    /// What the caller stated with `--facet`, in the order they named it.
    given: Vec<(String, String)>,
    /// What the caller stated with `--shelf`, absent when the case does not
    /// pass the flag.
    shelf: Option<&'static str>,
    /// What the caller stated with `--directory`, absent when the case does
    /// not pass the flag.
    directory: Option<&'static str>,
    /// What the caller stated with `--file-name`, absent when the case does
    /// not pass the flag.
    file_name: Option<&'static str>,
}

fn case(kind: &'static str, title: &'static str) -> Case {
    Case {
        kind,
        title,
        summary: None,
        relates: Vec::new(),
        given: Vec::new(),
        shelf: None,
        directory: None,
        file_name: None,
    }
}

impl Case {
    fn relating(mut self, relation: &str, target: &str) -> Self {
        self.relates
            .push((relation.to_string(), target.to_string()));
        self
    }

    /// A `--facet <name>=<value>` the caller states on the command line.
    fn stating(mut self, facet: &str, value: &str) -> Self {
        self.given.push((facet.to_string(), value.to_string()));
        self
    }

    /// A `--summary <text>` the caller states on the command line.
    fn summarizing(mut self, text: &'static str) -> Self {
        self.summary = Some(text);
        self
    }

    /// A `--shelf <name>` the caller states on the command line.
    fn on(mut self, shelf: &'static str) -> Self {
        self.shelf = Some(shelf);
        self
    }

    /// A `--directory <path>` the caller states on the command line.
    fn within(mut self, directory: &'static str) -> Self {
        self.directory = Some(directory);
        self
    }

    /// A `--file-name <name>` the caller states on the command line.
    fn file(mut self, name: &'static str) -> Self {
        self.file_name = Some(name);
        self
    }
}

/// The command line a case stands for, which is the header of its transcript
/// block. It is built from the case rather than written beside it, so a case
/// that states a facet cannot be recorded under a header that omits it.
fn invocation(case: &Case) -> String {
    let mut line = format!("=== new {} --title \"{}\"", case.kind, case.title);
    if let Some(summary) = case.summary {
        line.push_str(&format!(" --summary \"{summary}\""));
    }
    for (relation, target) in &case.relates {
        line.push_str(&format!(" --relates {relation}={target}"));
    }
    for (facet, value) in &case.given {
        line.push_str(&format!(" --facet {facet}={value}"));
    }
    if let Some(shelf) = case.shelf {
        line.push_str(&format!(" --shelf {shelf}"));
    }
    if let Some(directory) = case.directory {
        line.push_str(&format!(" --directory {directory}"));
    }
    if let Some(name) = case.file_name {
        line.push_str(&format!(" --file-name {name}"));
    }
    line
}

fn request<'a>(case: &'a Case) -> Request<'a> {
    Request {
        kind: case.kind,
        title: case.title,
        summary: case.summary,
        now: pinned(),
        relates: &case.relates,
        given: &case.given,
        place: Place {
            shelf: case.shelf,
            directory: case.directory,
            file_name: case.file_name,
        },
        drafted_by: None,
    }
}

/// Every case, in one order, so that the transcript reads top to bottom.
fn cases() -> Vec<Case> {
    vec![
        // What it writes.
        case("design_spec", "A scaffolded fourth part"),
        case("decision_record", "A scaffolded decision"),
        case("numbered", "A file named from its own identifier"),
        case("standalone", "A kind no relation may name"),
        case("decision_record", "A successor with a far half")
            .relating("supersedes", "SPEC-FIX-the-second-part"),
        case("decision_record", "A successor into a block with the key")
            .relating("supersedes", "SPEC-FIX-the-third-part"),
        case(
            "decision_record",
            "A successor into a document with no block",
        )
        .relating("supersedes", "DR-FIX-0007"),
        case("decision_record", "An assessment with no far half")
            .relating("assesses", "SPEC-FIX-the-first-part"),
        case("decision_record", "Two edges at once")
            .relating("supersedes", "SPEC-FIX-the-second-part")
            .relating("assesses", "SPEC-FIX-the-first-part"),
        // An agent's edges onto an anchor rather than a document. The verb
        // binds each through the resolver `headwater check` uses, so the two
        // agree on what a pattern reaches (HW-DR-0074).
        case("decision_record", "A governs pattern that matches an entry")
            .relating("governs", "corpus/code/*.txt"),
        case("decision_record", "A citation the file still owes")
            .relating("cited_in", "corpus/code/widget.txt"),
        // Two edges of one relation are two items under one key, and a
        // path that opens with `@` is quoted, so the front matter loads.
        // An edge onto a path writes no far half and sets no state, and the
        // same relation onto a document is owed both.
        case("decision_record", "A required half onto a path")
            .relating("realizes", "corpus/code/widget.txt"),
        case("decision_record", "A required half onto a document")
            .relating("realizes", "DR-FIX-0007"),
        case("decision_record", TWO_PATTERNS)
            .relating("governs", "corpus/code/*.txt")
            .relating("governs", "@scoped/widget.txt"),
        // A kind on three shelves, on the second. The folder, the layout and the
        // discriminator are that shelf's, and so is the folder that
        // `--directory` is held to.
        case("ambiguous", "On the second shelf").on("second_claim"),
        case("ambiguous", "Under the second shelf")
            .on("second_claim")
            .within("corpus/second/deeper"),
        case("ambiguous", "In the folder of the first shelf")
            .on("second_claim")
            .within("corpus/first"),
        // The third binds a folder, and `--facet` supplies it there.
        case("ambiguous", "On the third shelf")
            .on("third_claim")
            .stating("area", "billing")
            .stating("doc_type", "ambiguous"),
        case("decision_record", "On the only shelf").on("decisions"),
        // What it refuses. One case per branch of `Refusal`.
        case("nonesuch", "A kind nobody declared"),
        case("governed_document", "An abstract kind"),
        case("orphan", "A kind on no shelf"),
        case("ambiguous", "A kind on three shelves"),
        case("ambiguous", "A shelf of another kind").on("decisions"),
        case("ambiguous", "A shelf nobody declared").on("nonesuch"),
        case("decision_record", "The wrong shelf of a kind on one").on("first_claim"),
        case("orphan", "A shelf named for a kind on none").on("decisions"),
        case("misplaced", "A shelf that globs early"),
        case("contexted", "A shelf that binds a folder"),
        case("holed", "A layout with nothing to fill it"),
        case("decision_record", ""),
        case("unopened_record", "A regime with no initial state"),
        case("chaptered", "An integer nothing derives"),
        case("addressed", "A closed set nothing derives"),
        case("unmintable", "A pattern that cannot be read"),
        case("exhausted", "A sequence field that is full"),
        case("annexed", "A layout that lands on another shelf"),
        case("standard", "A relation endpoint with no scheme"),
        case("design_spec", "The first part"),
        case("decision_record", "An earlier decision"),
        case("decision_record", "A relation nobody declared").relating("flibberty", "DR-FIX-0007"),
        case("decision_record", "An edge a hook pays for").relating("traces_to", "DR-FIX-0007"),
        case("decision_record", "A source end the relation forbids")
            .relating("refines", "SPEC-FIX-the-first-part"),
        case("design_spec", "A target end the relation forbids").relating("refines", "DR-FIX-0007"),
        case("decision_record", "A target that resolves to nothing")
            .relating("supersedes", "DR-FIX-9999"),
        case("decision_record", "A governs pattern that matches no entry")
            .relating("governs", "src/nowhere/**"),
        case("decision_record", "A citation in a file that is not there")
            .relating("cited_in", "corpus/code/missing.txt"),
        case("decision_record", "A citation in a directory").relating("cited_in", "corpus/code"),
        case("decision_record", "A citation in a file that is not text")
            .relating("cited_in", "corpus/code/image.png"),
        case("decision_record", "A citation in a pattern")
            .relating("cited_in", "corpus/code/*.txt"),
        case("decision_record", "A path that two anchor kinds claim")
            .relating("ruled_in", "corpus/code/widget.txt"),
        // The source tree claims a Rust file now, and `comment-scan` claims it
        // too once the comment is there. The check then reads two identities,
        // so the verb refuses the edge now rather than write it (#1629).
        case(
            "decision_record",
            "A path that one kind claims now and two claim once cited",
        )
        .relating("checked_in", "corpus/code/gadget.rs"),
        // A file whose comments open with `#` is written, and the comment it
        // owes is a `#` comment (#2023). The extension decides the first, and
        // the `#!` line decides the second, which has no extension. Before
        // #2023 the verb refused both (#1629).
        case(
            "decision_record",
            "A citation in a file whose comments open with #",
        )
        .relating("cited_in", "corpus/code/probe.sh"),
        case(
            "decision_record",
            "A citation in a file whose first line names an interpreter",
        )
        .relating("cited_in", "corpus/code/runner"),
        // A claim withheld once cited is a claim, as `bind` counts it.
        case(
            "decision_record",
            "A path one kind claims now and a second withholds once cited",
        )
        .relating("checked_later", "corpus/code/gadget.rs"),
        // Only `comment-scan` is owed a comment in the syntax of the file,
        // and another resolver that reads a mark of the asserter is owed a
        // mark that names no comment.
        case(
            "decision_record",
            "A shell file a resolver other than comment-scan claims once cited",
        )
        .relating("noted_in", "corpus/code/probe.sh"),
        // What `--summary` does. It fills the facet in the `scent` role
        // directly, exactly as `--title` fills the one in the `name` role, so
        // it needs the same two cases the `name` role never needed a comment
        // for: stated, and stated as nothing.
        case("decision_record", "A scent role the caller states")
            .summarizing("What a reader learns before opening the file."),
        case("decision_record", "A scent role stated as blank spaces").summarizing("   "),
        // What `--facet` does. Every branch the flag can reach, including the
        // one where it succeeds, because the flag shipped with no case at all
        // and that is why the discriminator branch could discard a value in
        // silence.
        case("addressed", "A closed set the caller states").stating("audience", "internal"),
        case("addressed", "A closed set value outside it").stating("audience", "wibble"),
        case("design_spec", "A facet the kind does not require").stating("chapter", "3"),
        case("design_spec", "A facet the corpus root gives").stating("service", "planner"),
        case("design_spec", "A facet the state role decides").stating("status", "draft"),
        case("design_spec", "A discriminator the caller disagrees with")
            .stating("doc_type", "note"),
        case("design_spec", "A discriminator the caller agrees with")
            .stating("doc_type", "design_spec"),
        // A shelf path that binds a facet to a folder (HW-DR-0139). The
        // caller's value names the folder, the document does not restate it,
        // and a value that is not one literal segment names no folder.
        case("contexted", "A bound folder the caller names").stating("area", "billing"),
        case("contexted", "A bound folder that climbs").stating("area", ".."),
        case("contexted", "A bound folder with a glob").stating("area", "bill*"),
        case("contexted", "A bound folder with a question mark").stating("area", "bill?ing"),
        case("contexted", "A bound folder with a bracket").stating("area", "bill[ing"),
        case("contexted", "A bound folder with an open brace").stating("area", "bill{ing"),
        case("contexted", "A bound folder with a close brace").stating("area", "bill}ing"),
        case("contexted", "A bound folder that is two").stating("area", "bill/ing"),
        case("contexted", "A bound folder with a backslash").stating("area", "bill\\ing"),
        // A facet named twice (#2385), in front matter and in a folder, with
        // two values and with one. In the last two a value is wrong for a
        // second reason, and the repeat is what each reports.
        case("addressed", "A closed set stated twice")
            .stating("audience", "internal")
            .stating("audience", "public"),
        case("addressed", "A closed set stated twice alike")
            .stating("audience", "internal")
            .stating("audience", "internal"),
        case("contexted", "A bound folder named twice")
            .stating("area", "billing")
            .stating("area", "shipping"),
        // A repeat with another facet between, so that a reader of the
        // flag before alone does not see it.
        case("addressed", "A closed set stated twice apart")
            .stating("audience", "internal")
            .stating("chapter", "3")
            .stating("audience", "public"),
        case("contexted", "A bound folder named twice and once wrongly")
            .stating("area", "..")
            .stating("area", "billing"),
        case("design_spec", "A facet nobody asked for twice")
            .stating("chapter", "3")
            .stating("chapter", "4"),
        // A bound folder for the facet `--title` fills (#2385): the same
        // words, the slug, another title, and two titles of one slug.
        case("titled", "A folder of the same words").stating("title", "A folder of the same words"),
        case("titled", "A folder of the slug").stating("title", "a-folder-of-the-slug"),
        case("titled", "A folder of another title").stating("title", "other"),
        case("titled", "日本 guide").stating("title", "中国 guide"),
        // The folder rules come first, so a value that is no folder name
        // reports that, whether or not it names another title.
        case("titled", "A title folder that climbs").stating("title", ".."),
        case("titled", "Input/output").stating("title", "Input/output"),
        case("titled", "Input/output").stating("title", "input-output"),
        // What `--directory` does. A shelf that fixes the file name under a
        // glob does not decide the directory, so the caller names it; a shelf
        // that is one file needs no directory at all; and every other shelf
        // refuses the flag rather than dropping it.
        case("module_readme", "A fixed name with no directory"),
        case("module_readme", "A fixed name in a named directory").within("corpus/modules/alpha"),
        case("module_readme", "A fixed name with a trailing slash").within("corpus/modules/beta/"),
        case("module_readme", "A fixed name off the shelf").within("corpus/elsewhere/alpha"),
        case("module_readme", "A fixed name one level too deep")
            .within("corpus/modules/alpha/deeper"),
        case("module_readme", "A fixed name that climbs out").within("corpus/modules/../spec"),
        case("module_readme", "A fixed name from the root").within("/corpus/modules/alpha"),
        case("index_page", "A shelf that is one file"),
        case("index_page", "A single file with a directory").within("corpus"),
        case("decision_record", "A directory shelf with a directory").within("corpus/decisions"),
        // What a shelf that leaves a folder or a file name open takes (#2457).
        // A shelf whose last segment is a glob takes a folder under its own,
        // and refuses one outside it, compared by segments. A glob before the
        // last segment needs the folder. `--file-name` names the file where
        // the shelf's pattern and layout do not.
        case("decision_record", "A record in a domain folder").within("corpus/decisions/billing"),
        case("decision_record", "A record outside its shelf").within("corpus/elsewhere"),
        case("decision_record", "A record beside its shelf").within("corpus/decisionsx/billing"),
        case("decision_record", "A record that climbs out").within("corpus/decisions/../standards"),
        case("decision_record", "A record in a globbed folder").within("corpus/decisions/a*"),
        case("decision_record", "A proposal folder")
            .within("corpus/decisions/0007-a-proposal")
            .file("README.md"),
        case("decision_record", "A named file in the shelf folder").file("named.md"),
        case("spec_pair", "The technical half")
            .within("corpus/specifications/alpha")
            .file("technical.md"),
        case("spec_pair", "A specification with its slug").within("corpus/specifications/alpha"),
        case("spec_pair", "A specification with no folder").file("technical.md"),
        case("spec_pair", "A specification too deep")
            .within("corpus/specifications/alpha/deeper")
            .file("technical.md"),
        case("spec_pair", "A specification folder that climbs")
            .within("corpus/specifications/..")
            .file("technical.md"),
        case("spec_pair", "A specification in a globbed folder")
            .within("corpus/specifications/a*")
            .file("technical.md"),
        // A bound segment takes its value before the folder is read, so a
        // directory under another value's folder is off the shelf.
        case("contexted", "A bound folder with a folder under it")
            .stating("area", "billing")
            .within("corpus/contexts/billing/contracts/v2")
            .file("README.md"),
        case("contexted", "A bound folder with another value's folder")
            .stating("area", "billing")
            .within("corpus/contexts/shipping/contracts"),
        case("annexed", "An annex the deeper shelf claims").within("corpus/annexes/deep"),
        case("module_readme", "A fixed name renamed")
            .within("corpus/modules/alpha")
            .file("OTHER.md"),
        case("index_page", "A single file renamed").file("OTHER.md"),
        case("numbered", "A numbered record renamed").file("renamed.md"),
        case("decision_record", "A file name with a folder").file("x/y.md"),
        case("decision_record", "A file name that climbs").file(".."),
        case("decision_record", "A file name with a glob").file("a*.md"),
        case("decision_record", "A file name with no suffix").file("README"),
        case("decision_record", "A file name that is only the suffix").file(".md"),
        case("rootless", "A shelf that is a lone glob"),
        // What a shelf outside the corpus does. The census reads only what is
        // under a declared root, so a document written there would be
        // governed by nothing and named by no finding (#2253). The second
        // shelf's directory opens with the root's name and is still outside.
        case("stray", "A shelf under no corpus root"),
        case("seconded", "A shelf whose name opens with the root's"),
    ]
}

/// A shelf under none of the declared roots is refused, and the refusal names
/// the shelf and every root; a shelf under the second of two roots is placed
/// (#2253).
///
/// Two roots, so that a test that reads only the first root fails the second
/// half. Nothing is written by `propose`, so the refusal leaves no claim; the
/// CLI holds that half over a real tree.
#[test]
fn a_shelf_under_no_corpus_root_is_refused_and_one_under_the_second_root_is_placed() {
    let loaded = Loaded::over_roots(
        &fixtures_dir(),
        &["corpus", "corpus-b"],
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let stray = case("stray", "A shelf under no corpus root");
    match propose(&loaded.sources(), &request(&stray)) {
        Err(refusal) => {
            assert_eq!(variant(&refusal), "ShelfOutsideRoots", "{refusal}");
            let message = refusal.to_string();
            for named in ["`strays`", "elsewhere/notes/**", "`corpus`", "`corpus-b`"] {
                assert!(message.contains(named), "{named} is not named: {message}");
            }
        }
        Ok(plan) => panic!(
            "the verb placed {} under no corpus root, where the census never reads it",
            plan.path
        ),
    }
    let seconded = case("seconded", "A shelf under the second root");
    let plan = propose(&loaded.sources(), &request(&seconded))
        .unwrap_or_else(|refusal| panic!("a shelf under the second root is refused: {refusal}"));
    assert!(plan.path.starts_with("corpus-b/"), "{}", plan.path);
}

/// A shelf whose path is a lone glob names the repository root where that
/// root is a corpus root, and the document is written there with no `/` in
/// front (#2528). Under any other root the refusal of the transcript stands,
/// because the pattern then names no directory of the corpus.
#[test]
fn a_lone_glob_places_at_the_repository_root_where_that_root_is_a_corpus_root() {
    let rootless = case("rootless", "A shelf that is a lone glob").file("lone-one.md");
    for root in [".", "./", ""] {
        let loaded = Loaded::over_roots(
            &fixtures_dir(),
            &[root],
            &fixtures_dir().join("scaffold.taxonomy.yml"),
        );
        let plan = propose(&loaded.sources(), &request(&rootless))
            .unwrap_or_else(|refusal| panic!("`{root}`: refused: {refusal}"));
        assert_eq!(plan.path, "lone-one.md", "`{root}`");
    }
    let loaded = Loaded::over_roots(
        &fixtures_dir(),
        &["corpus"],
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    match propose(&loaded.sources(), &request(&rootless)) {
        Err(refusal) => assert_eq!(variant(&refusal), "ShelfPathNotLiteral", "{refusal}"),
        Ok(plan) => panic!("placed {} outside the corpus", plan.path),
    }
}

/// The facet that `--title` fills is the one in the `name` role, whatever the
/// taxonomy calls it, so that role decides which bound folder is compared with
/// the title (#2385). Two taxonomies hold the two directions: one calls the
/// facet `label`, and the other binds a facet called `title` with no role.
#[test]
fn the_name_role_decides_which_bound_folder_is_compared_with_the_title() {
    let path = fixtures_dir().join("scaffold.taxonomy.yml");
    let source = std::fs::read_to_string(&path).expect("the fixture taxonomy reads");
    let over = |text: String| {
        let resolved = headwater_yaml::load(&text)
            .unwrap_or_else(|errors| panic!("{errors:?}"))
            .value
            .as_map()
            .expect("a mapping")
            .clone();
        Loaded::resolved(&fixtures_dir(), &["corpus"], resolved)
    };
    let stated = |from: &str, to: &str| {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        source.replace(from, to)
    };

    let renamed = stated("\n  title:\n", "\n  label:\n")
        .replace("{title}", "{label}")
        .replace("require: [title]", "require: [label]");
    let loaded = over(renamed);
    let other = case("titled", "A first one").stating("label", "other");
    match propose(&loaded.sources(), &request(&other)) {
        Err(refusal) => {
            assert_eq!(variant(&refusal), "TitleDisagreesWithFolder", "{refusal}");
            assert!(refusal.to_string().contains("--facet label=a-first-one"));
        }
        Ok(plan) => panic!("the verb placed {} under another name", plan.path),
    }

    let loaded = over(stated("\n  title:\n    role: name\n", "\n  title:\n"));
    let other = case("titled", "A first one").stating("title", "other");
    let plan = propose(&loaded.sources(), &request(&other))
        .unwrap_or_else(|refusal| panic!("a facet with no role is compared: {refusal}"));
    assert_eq!(plan.path, "corpus/titled/other/a-first-one.md");
}

/// The root a corpus declares is read by segments, as the resolver reads it:
/// `.` and an empty root hold every path, and a trailing slash or a `./` makes
/// no difference (#2253). Root `.` is what an adopter writes whose corpus is
/// the repository root, and a test of the path against the root as a string
/// refuses every kind there.
#[test]
fn a_corpus_rooted_at_the_repository_root_refuses_no_shelf() {
    for roots in [
        &["."][..],
        &[""],
        &["./"],
        &["corpus/"],
        &["./corpus"],
        &["corpus", "corpus-b/"],
        // No root at all declares no corpus, which no resolved declaration
        // reaches, and refuses nothing.
        &[],
    ] {
        let loaded = Loaded::over_roots(
            &fixtures_dir(),
            roots,
            &fixtures_dir().join("scaffold.taxonomy.yml"),
        );
        let standalone = case("standalone", "A document under a root read by segments");
        if let Err(refusal) = propose(&loaded.sources(), &request(&standalone)) {
            panic!("roots {roots:?} refuse a shelf under them: {refusal}");
        }
    }
    let loaded = Loaded::over_roots(
        &fixtures_dir(),
        &["."],
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let stray = case("stray", "A shelf the repository root holds");
    if let Err(refusal) = propose(&loaded.sources(), &request(&stray)) {
        panic!("root `.` refuses a shelf outside `corpus`: {refusal}");
    }
}

/// A root written with backslashes reads as the same directories, as the
/// resolver reads it: `corpus\standalones` holds a shelf under
/// `corpus/standalones/**` and does not hold one under `corpus/decisions/**`
/// (#2253).
#[test]
fn a_root_written_with_backslashes_is_read_by_segments() {
    let loaded = Loaded::over_roots(
        &fixtures_dir(),
        &["corpus\\standalones"],
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let under = case("standalone", "A document under a backslashed root");
    if let Err(refusal) = propose(&loaded.sources(), &request(&under)) {
        panic!("root `corpus\\standalones` refuses a shelf under it: {refusal}");
    }
    let outside = case("decision_record", "A document beside a backslashed root");
    match propose(&loaded.sources(), &request(&outside)) {
        Err(refusal) => assert_eq!(variant(&refusal), "ShelfOutsideRoots", "{refusal}"),
        Ok(plan) => panic!(
            "root `corpus\\standalones` holds {}, which is outside it",
            plan.path
        ),
    }
}

/// The title of the case that names one relation twice.
const TWO_PATTERNS: &str = "Two patterns under one key";

/// The document `new` writes for two edges of one relation loads, and holds
/// both targets under one key with the strings the caller wrote.
///
/// A transcript records the bytes and does not parse them. A second key of
/// one name, or a plain path that opens with `@`, which YAML reserves, is a
/// document the next command refuses, and only a parse shows it (#1560).
#[test]
fn two_edges_of_one_relation_load_as_one_key_with_both_targets() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let case = cases()
        .into_iter()
        .find(|case| case.title == TWO_PATTERNS)
        .expect("the case is in the table");
    let plan = propose(&loaded.sources(), &request(&case)).expect("both patterns bind");
    let rendered = write::render(&plan);
    let front = rendered
        .strip_prefix("---\n")
        .and_then(|rest| rest.split("\n---\n").next())
        .expect("a front-matter block");
    let document = headwater_yaml::load(front)
        .unwrap_or_else(|errors| panic!("the front matter does not load: {errors:?}\n{front}"))
        .value;
    let governs: Vec<String> = document
        .as_map()
        .and_then(|map| map.get("relations"))
        .and_then(|relations| relations.value.as_map())
        .and_then(|relations| relations.get("governs"))
        .and_then(|governs| governs.value.as_seq())
        .expect("one `governs` key holding a sequence")
        .iter()
        .filter_map(|item| item.value.as_scalar())
        .map(|scalar| headwater_yaml::core_schema::as_str(scalar).to_string())
        .collect();
    assert_eq!(governs, vec!["corpus/code/*.txt", "@scoped/widget.txt"]);
}

/// A file one anchor kind claims now and a second claims once it is cited is
/// refused, and the check agrees: once the comment is there, `bind` reads the
/// same file as two identities (#1629).
///
/// The verb asked the second kind only where the first refused, so it wrote
/// the edge as `code_path`, and the check reported the edge as ambiguous the
/// moment the comment it named was added.
#[test]
fn a_path_one_kind_claims_now_and_two_claim_once_cited_is_refused_as_the_check_reads_it() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let once_cited = cases()
        .into_iter()
        .find(|case| case.title == "A path that one kind claims now and two claim once cited")
        .expect("the case is in the table");
    let refusal = match propose(&loaded.sources(), &request(&once_cited)) {
        Err(refusal) => refusal.to_string(),
        Ok(plan) => panic!(
            "the verb wrote an edge the check reads as ambiguous once cited\n{}",
            render_plan(&plan)
        ),
    };
    assert!(
        refusal.contains("code_path and test_site both claim this string"),
        "the refusal names both kinds\n{refusal}"
    );

    // The identifier the verb would mint, which is the one the comment cites.
    let asserter = propose(
        &loaded.sources(),
        &request(&case("decision_record", "The asserter")),
    )
    .expect("an unrelated decision is proposed")
    .minting
    .expect("a minted identifier")
    .id;

    // The same file, once the comment the verb would have named is there.
    let tree = Scratch(std::env::temp_dir().join(format!(
        "headwater-scaffold-once-cited-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&tree);
    std::fs::create_dir_all(tree.join("corpus/code")).expect("the tree is made");
    let source = std::fs::read_to_string(fixtures_dir().join("corpus/code/gadget.rs"))
        .expect("the fixture reads");
    std::fs::write(
        tree.join("corpus/code/gadget.rs"),
        format!("// {asserter}\n{source}"),
    )
    .expect("the cited copy is written");
    let corpus = Corpus::new(tree.to_path_buf(), "corpus");
    let resolvers = Resolvers::over(&corpus)
        .with(Box::new(CommentScan::new(
            &*tree,
            "DR-FIX-",
            std::collections::BTreeSet::from([asserter.clone()]),
        )))
        .expect("one resolver of each name");
    let bound = headwater_graph::edges::bind(
        &["corpus/code/gadget.rs".to_string()],
        &asserter,
        None,
        &["code_path".to_string(), "test_site".to_string()],
        &loaded.index,
        &loaded.relations,
        &resolvers,
    );
    assert!(
        matches!(
            bound,
            headwater_graph::edges::Target::Unbound(
                headwater_graph::edges::Unbound::AmbiguousAnchor { .. }
            )
        ),
        "the check reads the cited file as two identities: {bound:?}"
    );
}

/// Every case over the fixture corpus, recorded whole.
#[test]
fn every_case_over_the_fixture_corpus_matches_the_recorded_transcript() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let sources = loaded.sources();

    let mut transcript = String::new();
    for case in cases() {
        transcript.push_str(&invocation(&case));
        transcript.push_str("\n\n");
        let request = request(&case);
        match propose(&sources, &request) {
            Err(refusal) => {
                transcript.push_str(&format!("refused, {}\n", variant(&refusal)));
                transcript.push_str(&format!("  {refusal}\n"));
            }
            Ok(plan) => transcript.push_str(&render_plan(&plan)),
        }
        transcript.push('\n');
    }

    compare(&fixtures_dir().join("scaffold.transcript"), &transcript);
}

/// Every branch of `Refusal`, named once.
///
/// The macro writes two things from this one list: [`variant`], which gives a
/// refusal its name so that a test asserts against a name rather than a shape,
/// and `BRANCHES`, which is what [`every_refusal_branch_has_a_case`] holds the
/// suite to. They were two hand-kept lists until the `--facet` refusals showed
/// what that costs: three branches were in the match and absent from the
/// constant, so a test whose name claims total coverage quietly excluded them,
/// and the whole flag shipped with no fixture. One list cannot drift from
/// itself.
///
/// The match is exhaustive rather than a `_ =>`, so a branch added to the enum
/// does not compile until it is named here, and it is then in `BRANCHES` and
/// fails the coverage test until a case reaches it.
macro_rules! branches {
    ($($name:ident),+ $(,)?) => {
        fn variant(refusal: &Refusal) -> &'static str {
            match refusal {
                $(Refusal::$name { .. } => stringify!($name),)+
            }
        }

        const BRANCHES: &[&str] = &[$(stringify!($name)),+];
    };
}

branches![
    KindUnknown,
    KindAbstract,
    KindUnshelved,
    KindOnManyShelves,
    KindNotOnShelf,
    ShelfPathNotLiteral,
    FolderFacetNeeded,
    FolderValueNotASegment,
    TitleDisagreesWithFolder,
    DirectoryNeeded,
    DirectoryOffShelf,
    DirectoryNotAsked,
    FileNameNotAsked,
    FileNameNotASegment,
    LayoutUnresolved,
    TitleEmpty,
    FacetUndeterminable,
    FacetRepeated,
    FacetNotAsked,
    FacetFromRoot,
    FacetDetermined,
    FacetIsDiscriminator,
    FacetNotPermitted,
    SchemeUnreadable,
    MintRefused,
    Unnameable,
    IdentifierTaken,
    ShelfOutsideRoots,
    PathTaken,
    PlacementDoesNotResolve,
    RelationUnknown,
    RelationNotScaffolded,
    EndpointNotPermitted,
    ClaimUnwritable,
    TargetUnresolved,
    AnchorUnresolved,
    ReciprocalUnwritable,
    TargetUnopened,
    DocumentUncreated,
    WriteHalted,
    NotOneDocument,
];

fn render_plan(plan: &Plan) -> String {
    let mut out = String::new();
    out.push_str(&format!("wrote {}\n", plan.path));
    match &plan.minting {
        Some(minting) => out.push_str(&format!(
            "identifier {} under `{}`, allocation {}, reconciled from {}\n",
            minting.id,
            minting.scheme,
            minting.allocation.as_deref().unwrap_or("unstated"),
            minting
                .reconciled_from
                .map(|value| value.to_string())
                .unwrap_or_else(|| "nothing".to_string())
        )),
        None => out.push_str("no identifier\n"),
    }
    // What the identifier claim store is owed, which is a member of the plan
    // rather than a reading a caller makes. It is printed for every case so
    // that a change to `headwater_check::claim::kind_takes_a_claim` moves a recorded
    // transcript rather than passing silently.
    out.push_str(&match headwater_scaffold::claim::claimed(plan) {
        Some(claim) => format!("claim {claim}\n"),
        None => "no claim\n".to_string(),
    });
    for field in &plan.fields {
        let origin = match field.origin.is_scaffolded() {
            true => "scaffolded",
            false => "hand entry",
        };
        out.push_str(&format!(
            "  {} = {} [{origin}: {}]\n",
            field.key,
            field.value,
            field.origin.reason()
        ));
    }
    for edge in &plan.edges {
        out.push_str(&format!(
            "  edge {} -> {} [created_by: {}]\n",
            edge.relation, edge.target, edge.created_by
        ));
        match (&edge.reciprocal, &edge.owed) {
            (Some(half), _) => out.push_str(&format!(
                "    far half `{}` into {}\n",
                half.relation, half.path
            )),
            (None, Some(owed)) => out.push_str(&format!(
                "    far half `{}` owed by {} once it leaves `{}`\n",
                owed.half.relation, owed.half.path, owed.until
            )),
            (None, None) => out.push_str("    no far half\n"),
        }
        if let Some(state) = &edge.sets_target_state {
            out.push_str(&format!("    sets `{state}` on the target, later\n"));
        }
        if let Some(anchor) = &edge.anchor {
            out.push_str(&format!(
                "    anchor `{}`, matched {}\n",
                anchor.anchor_kind,
                match anchor.matched {
                    Some(1) => "1 entry".to_string(),
                    Some(count) => format!("{count} entries"),
                    None => "no stated count".to_string(),
                }
            ));
            if let Some(owes) = &anchor.owes {
                out.push_str(&format!("    owes: {owes}\n"));
            }
        }
    }
    let assisted = plan.assisted();
    out.push_str(&format!(
        "assisted {} of {} — fields {}/{}, sections {}/{}, identifier {}/{}, halves {}/{}\n",
        assisted.supplied(),
        assisted.total(),
        assisted.fields.0,
        assisted.fields.1,
        assisted.sections.0,
        assisted.sections.1,
        assisted.identifier.0,
        assisted.identifier.1,
        assisted.edge_halves.0,
        assisted.edge_halves.1,
    ));
    out.push_str("--- the document ---\n");
    out.push_str(&write::render(plan));
    out
}

/// Every scheme this repository and the fixture taxonomy declare, minted and
/// then read back by the rule that checks an identifier.
///
/// The property, stated once: **what the minter writes, the check admits.** It
/// is what makes one grammar one grammar. A second parser in the scaffolder
/// would pass its own tests and fail this one.
#[test]
fn what_the_minter_writes_the_rule_admits() {
    let mut checked = 0;
    for source in [
        fixtures_dir().join("scaffold.taxonomy.yml"),
        repository_root().join(".headwater/taxonomy.lock"),
    ] {
        let root = match source.file_name().and_then(|name| name.to_str()) {
            Some("taxonomy.lock") => headwater_lock::at(&repository_root())
                .expect("the committed lock")
                .taxonomy
                .clone(),
            _ => load_map(&source),
        };
        let shape = Shape::read(&root).expect("the shape reads");
        for scheme in &shape.identifier_schemes {
            let Ok(template) = Template::parse(&scheme.pattern, &scheme.namespace) else {
                // A pattern the reader refuses is a scheme the minter issues
                // nothing under, which `Refusal::SchemeUnreadable` records in
                // the transcript above.
                continue;
            };
            for sequence in [0_u64, 1, 42, 9999] {
                // A value past the declared width has no identifier under this
                // scheme at all, which is the other half of the grammar and its
                // own test below. What matters here is that the minter never
                // writes a string the rule then refuses.
                let Ok(minted) = template.mint(Some("a-slug-somebody-chose"), Some(sequence))
                else {
                    continue;
                };
                assert!(
                    template.admits(&minted),
                    "the minter wrote `{minted}` under `{}`, and the rule refuses it",
                    scheme.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no scheme reached this test");
}

/// The `provenance:` block of a rendered document, from its key to the last
/// line indented under it.
fn provenance_block(rendered: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in rendered.lines() {
        if line == "provenance:" {
            inside = true;
        } else if inside && !line.starts_with("  ") {
            break;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Every document `headwater new` writes states `warrant: asserted`, and
/// nothing more of the provenance block.
///
/// A document with no warrant switches off `warrant.evidence.unsupported` on
/// every edge that points at it, and `warrant.value.not_permitted` and
/// `warrant.acceptance.unpaired` on the document itself (#1409). The
/// scaffolder writes `asserted` because nobody has accepted the document yet,
/// and it writes no `accepted_by`, because [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) forbids one at `asserted`.
///
/// The second half binds the check side. The target of
/// `a_target_as_the_scaffolder_writes_it_is_reported_rather_than_skipped` in
/// `headwater-check` is a committed file, because `headwater-check` cannot
/// dev-depend on this crate without a cycle. Its provenance block is held here
/// byte for byte against what this crate renders for an `interface_contract`
/// under this repository's committed lock.
#[test]
fn every_kind_the_scaffolder_writes_states_warrant_asserted() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let sources = loaded.sources();
    let mut written = 0;
    for case in cases() {
        let Ok(plan) = propose(&sources, &request(&case)) else {
            continue;
        };
        let rendered = write::render(&plan);
        let document = headwater_doc::parse(&rendered)
            .unwrap_or_else(|errors| panic!("{}: {errors:?}", invocation(&case)));
        assert_eq!(
            headwater_doc::warrant(&document.facets),
            Some("asserted"),
            "{} writes no `warrant: asserted`:\n{rendered}",
            invocation(&case)
        );
        assert_eq!(
            provenance_block(&rendered),
            "provenance:\n  warrant: asserted\n",
            "{} writes more than the warrant into its provenance block",
            invocation(&case)
        );
        written += 1;
    }
    assert!(written > 0, "no case reached a written document");

    let root = repository_root();
    let repository = Loaded::resolved(
        &root,
        &["docs"],
        headwater_lock::at(&root)
            .expect("the committed lock")
            .taxonomy
            .clone(),
    );
    let contract = case(
        "interface_contract",
        "A contract the scaffolder writes for a fixture",
    );
    let plan = propose(&repository.sources(), &request(&contract))
        .unwrap_or_else(|refusal| panic!("{}: {refusal}", invocation(&contract)));
    let target = root.join("engine/crates/check/fixtures/evidence-basis/interfaces/scaffolded.md");
    let committed =
        std::fs::read_to_string(&target).unwrap_or_else(|e| panic!("{}: {e}", target.display()));
    assert_eq!(
        provenance_block(&committed),
        provenance_block(&write::render(&plan)),
        "{} no longer carries the provenance block `headwater new` writes",
        target.display()
    );
}

/// Every branch of `Refusal` is reached by a case of the transcript.
///
/// The rule this enforces is the one [the check layer](../../../../docs/spec/check-layer.md) states about a check: a refusal
/// with no fixture does not ship. `BRANCHES` is the list the `branches!` macro
/// above writes out of the same names `variant` matches on, so no branch can be
/// left out of it. Five branches no `propose` case reaches are named below with
/// the file that holds each one, so that the gap is stated rather than left for
/// a reader to notice.
#[test]
fn every_refusal_branch_has_a_case() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let sources = loaded.sources();
    let mut reached: Vec<&'static str> = Vec::new();
    for case in cases() {
        let request = request(&case);
        if let Err(refusal) = propose(&sources, &request) {
            reached.push(variant(&refusal));
        }
    }
    // The branches no `propose` case reaches, and the file that holds each.
    // `ReciprocalUnwritable` fires on a document whose front matter the splice
    // could not read, which is [`the_splice_refuses_rather_than_corrupts`]
    // below. The other four are the write phase, and every one of them has a
    // case in `tests/writing.rs` — named here rather than counted, so a branch
    // that arrives with no fixture is a failure of this test.
    reached.push("ReciprocalUnwritable");
    reached.push("TargetUnopened");
    reached.push("DocumentUncreated");
    reached.push("WriteHalted");
    reached.push("NotOneDocument");
    // The claim writer, whose one refusal is an occupied path. It is in
    // `tests/writing.rs` beside the four above, because `propose` writes
    // nothing and so cannot reach it.
    reached.push("ClaimUnwritable");

    let missing: Vec<&&str> = BRANCHES
        .iter()
        .filter(|branch| !reached.contains(branch))
        .collect();
    assert!(
        missing.is_empty(),
        "these refusals ship with no fixture: {missing:?}"
    );
}

/// A value the claim store holds is refused, and the allocator steps over it.
///
/// Two readings of one question, and this is the second. `propose` already
/// refuses an identifier a document of the corpus declares; the store is the
/// other set that feeds the same refusal, and it is the set that carries what
/// another branch has taken. Without a case here the store's half of
/// `Refusal::IdentifierTaken` would ship with no fixture, and
/// `every_refusal_branch_has_a_case` cannot tell the two routes apart.
///
/// The second half is what makes the first half rare. `mint()` takes the
/// maximum of the corpus and the store, so a claim on the next value moves the
/// allocator past it rather than into it. The refusal is reachable only where
/// an identifier was written by hand.
#[test]
fn a_value_the_store_holds_is_taken_and_the_allocator_mints_past_it() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    fn ask<'a>(title: &'a str) -> Request<'a> {
        Request {
            kind: "decision_record",
            title,
            summary: None,
            now: pinned(),
            relates: &[],
            given: &[],
            place: Default::default(),
            drafted_by: None,
        }
    }

    // What the corpus alone allows. The fixture tree spends up to 0007, so the
    // free value is 0008 and this run takes it.
    let free = propose(
        &loaded.sources(),
        &ask("A decision the store knows nothing about"),
    )
    .expect("the corpus offers a free value");
    let taken = free
        .minting
        .as_ref()
        .expect("a minted identifier")
        .id
        .clone();
    assert_eq!(taken, "DR-FIX-0008");

    // The same corpus, with a store that holds exactly that value. The
    // allocator now mints past it, and the refusal below is what stops a hand
    // written identifier from landing on it.
    let claims = headwater_check::claim::Claims::of(vec![headwater_check::claim::Claim {
        scheme: "decision_id".to_string(),
        id: taken.clone(),
        claimant: "corpus/decisions/on-another-branch.md".to_string(),
        special: false,
    }]);
    let sources = Sources {
        claims: &claims,
        ..loaded.sources()
    };
    let past = propose(&sources, &ask("A decision minted against the store"))
        .expect("the store moves the bound and does not block it");
    assert_eq!(
        past.minting.as_ref().expect("a minted identifier").id,
        "DR-FIX-0009",
        "the allocator took the maximum of the corpus and the store"
    );

    // The claimant is preserved rather than overwritten, which is what makes
    // the refusal in `propose` worth having at all: the store still names the
    // document on the other branch after a run that minted past it.
    assert_eq!(
        claims.claimant("decision_id", &taken),
        Some("corpus/decisions/on-another-branch.md")
    );
}

/// A value that only a ref of the local repository claims is skipped by the
/// allocator, and it is not taken on this tree (#2433).
///
/// The tree's own store is empty here, so the claim on the ref is the only
/// reader that knows `DR-FIX-0008` is spent. The mint is `DR-FIX-0009`, the
/// plan names the ref that raised the bound, and `propose` refuses nothing:
/// the ref's claims move the maximum and are never asked whether a value is
/// taken.
#[test]
fn a_value_only_a_ref_claims_is_skipped_and_not_taken() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let ask = Request {
        kind: "decision_record",
        title: "A decision minted against a ref",
        summary: None,
        now: pinned(),
        relates: &[],
        given: &[],
        place: Default::default(),
        drafted_by: None,
    };
    let empty = headwater_check::claim::Claims::empty();
    let refs = headwater_scaffold::OnRefs {
        read: Ok(2),
        claims: vec![
            headwater_scaffold::RefClaim {
                scheme: "decision_id".to_string(),
                id: "DR-FIX-0008".to_string(),
                reference: "refs/heads/peer".to_string(),
            },
            // Another scheme's claim, at a higher value, moves nothing here.
            headwater_scaffold::RefClaim {
                scheme: "requirement_id".to_string(),
                id: "DR-FIX-0042".to_string(),
                reference: "refs/remotes/origin/other".to_string(),
            },
        ],
    };
    let sources = Sources {
        claims: &empty,
        refs: Some(&refs),
        ..loaded.sources()
    };
    let plan = propose(&sources, &ask).expect("a value a ref claims is skipped, not taken");
    let minting = plan.minting.as_ref().expect("a minted identifier");
    assert_eq!(
        minting.id, "DR-FIX-0009",
        "the allocator took the maximum of the corpus and the refs"
    );
    assert_eq!(
        minting.coverage,
        Some(headwater_scaffold::Coverage::Refs {
            refs: 2,
            raised_by: Some("refs/heads/peer".to_string()),
        })
    );

    // A ref whose claim the tree's own store already passes raises nothing,
    // so the plan names no ref.
    let ahead = headwater_check::claim::Claims::of(vec![headwater_check::claim::Claim {
        scheme: "decision_id".to_string(),
        id: "DR-FIX-0010".to_string(),
        claimant: "corpus/decisions/on-this-tree.md".to_string(),
        special: false,
    }]);
    let sources = Sources {
        claims: &ahead,
        refs: Some(&refs),
        ..loaded.sources()
    };
    let plan = propose(&sources, &ask).expect("the tree's store bounds the mint");
    let minting = plan.minting.as_ref().expect("a minted identifier");
    assert_eq!(minting.id, "DR-FIX-0011");
    assert_eq!(
        minting.coverage,
        Some(headwater_scaffold::Coverage::Refs {
            refs: 2,
            raised_by: None,
        }),
        "a ref that raised nothing is not named"
    );

    // Refs that could not be read leave today's bound, and say why.
    let unread = headwater_scaffold::OnRefs {
        read: Err("no git work tree".to_string()),
        claims: Vec::new(),
    };
    let sources = Sources {
        claims: &empty,
        refs: Some(&unread),
        ..loaded.sources()
    };
    let plan = propose(&sources, &ask).expect("the tree alone offers a value");
    let minting = plan.minting.as_ref().expect("a minted identifier");
    assert_eq!(minting.id, "DR-FIX-0008");
    assert_eq!(
        minting.coverage,
        Some(headwater_scaffold::Coverage::TreeOnly {
            why: "no git work tree".to_string(),
        })
    );
}

/// The store's half of `Refusal::IdentifierTaken` is unreachable here, and the
/// reason is the assertion above rather than a claim about the code.
///
/// `propose` asks the store whether the value it just minted is claimed. For a
/// scheme whose pattern carries a `{seq}` that question cannot answer yes,
/// because `mint()` took the maximum of the corpus and the store one step
/// earlier. Every scheme of this fixture taxonomy and every `reconcile-first`
/// scheme of the shipped package is `{seq}`-patterned, so no case in this
/// workspace reaches it.
///
/// It is reachable two ways, and this states both rather than leaving a reader
/// to find them. A scheme that declares `reconcile-first` over a `{slug}`
/// pattern mints no sequence, so `mint()` has no maximum to take and the store
/// is the only reader of the question; `taxonomy validate` admits such a
/// scheme and no taxonomy in this workspace declares one. And the branch is a
/// guard on the allocator itself: deleting the store from `mint()`'s chain
/// and running the test above turns its clean mint into that refusal, which is
/// measured rather than argued. So an allocator that stopped reading the store
/// would refuse rather than silently mint onto a claimed value.
#[test]
fn no_scheme_in_this_workspace_reaches_the_stores_half_of_identifier_taken() {
    let loaded = Loaded::over(
        &fixtures_dir(),
        "corpus",
        &fixtures_dir().join("scaffold.taxonomy.yml"),
    );
    let sequenced: Vec<&str> = loaded
        .shape
        .identifier_schemes
        .iter()
        .filter(|scheme| scheme.allocation.as_deref() == Some("reconcile-first"))
        .map(|scheme| scheme.name.as_str())
        .collect();
    assert!(
        !sequenced.is_empty(),
        "no scheme here allocates reconcile-first, so this test proves nothing"
    );
    for name in sequenced {
        let scheme = loaded
            .shape
            .identifier_schemes
            .iter()
            .find(|scheme| scheme.name == name)
            .expect("the scheme");
        assert!(
            scheme.pattern.contains("{seq"),
            "`{name}` allocates reconcile-first over `{}`, which mints no \
             sequence, so the store is the only bound and the refusal this \
             test says is unreachable now is",
            scheme.pattern
        );
    }
}

/// A front matter the splice cannot read refuses, and writes nothing.
///
/// The splice assumes a two-space nesting that no declaration states. The
/// assumption is safe because it is tested here rather than trusted: the
/// function parses its own result and looks for the half it wrote.
#[test]
fn the_splice_refuses_rather_than_corrupts() {
    let half = headwater_scaffold::Half {
        relation: "superseded_by".to_string(),
        path: "corpus/spec/02-the-second-part.md".to_string(),
        id: "DR-FIX-0008".to_string(),
        members: None,
        attributes: Vec::new(),
    };

    // No front matter at all.
    let refused = write::splice("# A document with no block\n", &half);
    assert!(matches!(refused, Err(Refusal::ReciprocalUnwritable { .. })));

    // A block that never closes.
    let refused = write::splice("---\nid: DR-FIX-0009\n\n# Nothing closed it\n", &half);
    assert!(matches!(refused, Err(Refusal::ReciprocalUnwritable { .. })));

    // And the case that works, so that the two are told apart by this test and
    // not only by the transcript.
    let spliced = write::splice("---\nid: DR-FIX-0009\n---\n\n# A document\n", &half)
        .expect("a plain block splices");
    assert!(spliced.contains("  superseded_by:\n    - DR-FIX-0008"));
}

/// A sequence past the declared width is refused rather than written short.
///
/// The other half of the grammar. `DR-FIX-42` is not `DR-FIX-0042` written
/// short: it is a second string, and an index that held both would resolve one
/// name to two documents.
#[test]
fn a_sequence_past_the_width_is_refused() {
    let template = Template::parse("DR-{namespace}-{seq:04d}", "FIX").expect("the template");
    assert!(template.mint(None, Some(9999)).is_ok());
    let refused = template.mint(None, Some(10_000));
    assert!(
        refused.is_err(),
        "a five-digit value filled a four-digit field: {refused:?}"
    );
}
