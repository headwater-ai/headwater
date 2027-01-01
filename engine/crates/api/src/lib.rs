// SPDX-License-Identifier: Apache-2.0
//! The library under the `headwater` binary: one load of a corpus, as a value.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md) says the CLI is a
//! thin shell over a library API. This crate is the first piece of that API
//! which the shell and an in-process caller (`lsp`, `hook`, `mcp`) share. It
//! has no `clap` and no `headwater-fetch`, so a caller that links it parses no
//! command line and opens no socket.
//!
//! # Nothing here writes to a stream
//!
//! [`Session::open`] returns a refusal as a [`LoadError`] and the unmet engine
//! range as [`Session::engine_unmet`]. Neither prints. The binary paints and
//! prints both, once per process for the range, and a long-lived caller reads
//! them on each session it opens (#1959). `tests/verbs.rs` in `headwater-cli`
//! holds that no file under `src/` names a print macro or an exit code.

pub mod backlinks;
pub mod corpora;
pub mod live;

use headwater_census::census;
use headwater_census::shelves::{DeclarationError, Taxonomy};
use headwater_census::walk::Corpus;
use headwater_check::{Cache, Context, Declared, Register, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::Surface;
use std::path::Path;

/// The projection plan of one side, under an identity the caller supplies.
///
/// The identity is a parameter here and nowhere else. Every other caller builds
/// the plan of the run it is in and takes the identity of that run, which is
/// what makes a written projection a statement about the lock beside it. This
/// caller is comparing two taxonomies over one repository, and the repository
/// has one identity for the length of the comparison.
pub fn plan_of(
    root: &Path,
    loaded: &Session,
    identity: &headwater_generate::Identity,
) -> Result<headwater_generate::Plan, String> {
    let projections = loaded.projections().map_err(|errors| {
        errors
            .iter()
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    Ok(headwater_generate::plan(
        &loaded.surface(),
        &loaded.census,
        &projections,
        identity,
        &loaded.runs(root),
        headwater_verbs::VERBS,
    ))
}

/// Whether `root` holds no `.git` and a directory above it does: a root in a
/// subfolder of a work tree, by two file tests and no git process. A root
/// that declares no `agent_rules` still asks git for its prefix then, because
/// the rule files its last declaration wrote at the top level are orphans
/// that only the prefix finds (HW-DR-0128). A root at the top level asks
/// nothing.
fn below_a_work_tree(root: &Path) -> bool {
    if root.join(".git").exists() {
        return false;
    }
    let Ok(resolved) = root.canonicalize() else {
        return false;
    };
    resolved
        .ancestors()
        .skip(1)
        .any(|above| above.join(".git").exists())
}

/// The taxonomy one load runs against, and where it came from.
///
/// Every verb but one takes this from `.headwater/taxonomy.lock`, which [the engine architecture](../../../../docs/spec/engine-architecture.md)
/// fixes as the one thing downstream reads. `taxonomy diff` takes a second one
/// out of a published artifact, so that the same phases run twice over one tree
/// and a difference is attributable to the schema. The type exists so that the
/// second case is not a lock value that no lock file produced: a candidate
/// carries no `lock` and therefore reaches no rule that reads one.
pub struct Bound {
    pub package: String,
    pub version: String,
    /// The digest of the canonical taxonomy text, which is a component of every
    /// cache key a run writes.
    pub digest: String,
    pub taxonomy: headwater_yaml::Mapping,
    pub adoption: Option<headwater_yaml::Mapping>,
    /// Where the taxonomy came from, as a path a reader can open. It reaches a
    /// finding, because two rules of the register are about the taxonomy rather
    /// than about the corpus and a finding carries a path.
    pub source: String,
    /// The taxonomy sources this repository's lock records, as root-relative
    /// names where they sit under the root. The governed scope reading leaves
    /// their top directories out of the tree. A candidate carries the lock's
    /// sources and not its own, so both sides of `taxonomy diff` read the
    /// scope against one tree (#2118).
    pub sources: Vec<String>,
    /// The lock this was read from, and `None` for a candidate.
    ///
    /// One rule of `headwater conformance` asks whether the lock is current
    /// against the sources on disk, which is a question about a committed file
    /// and not about a taxonomy. So that verb needs the whole value and this is
    /// where it says so.
    pub lock: Option<headwater_lock::Lock>,
}

impl Bound {
    /// What this repository committed.
    pub fn of(lock: headwater_lock::Lock) -> Bound {
        Bound {
            package: lock.package.clone(),
            version: lock.version.clone(),
            digest: lock.digest.clone(),
            taxonomy: lock.taxonomy.clone(),
            adoption: lock.adoption.clone(),
            source: headwater_lock::LOCK.to_string(),
            sources: lock
                .sources
                .iter()
                .map(|source| source.path.clone())
                .collect(),
            lock: Some(lock),
        }
    }

    /// A taxonomy out of a published artifact, carrying this repository's own
    /// adoption payload and its own taxonomy sources, both from `consumer`,
    /// the side the lock carries.
    ///
    /// The payload rides along so that the two loads of a comparison differ in
    /// the taxonomy and in nothing else. It reclassifies a finding and never an
    /// instance, and the comparison reads instances, so it changes no dimension
    /// either way. Passing it anyway means that no future reader of it has to
    /// discover which of the two sides carried one.
    ///
    /// The sources ride along for the same reason (#2118). They decide which
    /// top directories of the root are the taxonomy and which are the tree the
    /// governed scope is read against, and that is a fact of this repository
    /// and not of the candidate. The candidate's own sources name the place
    /// the artifact was fetched to, so a candidate fetched under the root would
    /// turn that directory into taxonomy and this repository's taxonomy
    /// directory into a tree.
    pub fn candidate(
        package: &str,
        version: &str,
        resolution: &headwater_resolve::Resolution,
        consumer: &Bound,
        source: &str,
    ) -> Bound {
        Bound {
            package: package.to_string(),
            version: version.to_string(),
            digest: headwater_lock::digest(&resolution.render()),
            taxonomy: resolution.taxonomy.clone(),
            adoption: consumer.adoption.clone(),
            source: source.to_string(),
            sources: consumer.sources.clone(),
            lock: None,
        }
    }
}

pub struct Session {
    pub bound: Bound,
    /// Where the lock this session bound sits, and `None` for a candidate,
    /// which no lock file holds. An export states the digest of these bytes
    /// as `source.lock` (#2221), and [`Session::lock_file`] reads them when a
    /// caller asks, so a load that writes no export reads the file once.
    pub lock_at: Option<std::path::PathBuf>,
    /// What this repository takes and what it walks. Held because the corpus
    /// descriptor states the root and the exclusions, and re-reading the
    /// declaration to build one would be a second read that a later edit can
    /// pull apart from this one.
    pub consumer: headwater_resolve::package::Consumer,
    pub census: headwater_census::census::Census,
    pub graph: Graph,
    pub shape: Shape,
    pub taxonomy: Taxonomy,
    pub relations: Declarations,
    pub register: Register,
    /// The committed observation snapshot, read off the tree beside the corpus
    /// for the reason `claims` is: a fact about what this repository has seen
    /// run, and not a declaration the taxonomy carries. See
    /// [`headwater_check::observation`].
    pub observations: headwater_check::Observations,
    /// The digest pin, held against the vendored package's bytes. Taken once
    /// per load and never cached, for the reason `observations` is read here:
    /// a fact about the tree beside the corpus. See [`headwater_check::pin`].
    pub pin: headwater_check::pin::Pin,
    /// The lock held against the sources it was resolved from, taken once per
    /// load and never cached, for the reason `pin` is. `None` for a candidate,
    /// which carries no lock, and where the package is not on disk. See
    /// [`headwater_check::lock_stale`].
    pub lock_stale: Option<headwater_check::lock_stale::Stale>,
    /// The corpus root's path below the top level of its git work tree, as
    /// `git rev-parse --show-prefix` prints it. Asked of git once per load,
    /// and only where the lock declares an `agent_rules`, the one kind it
    /// moves (HW-DR-0128). Empty otherwise, at the top level, and outside a
    /// work tree. [`Session::projections`] carries it to every plan.
    pub prefix: String,
    /// Every `agent_rules` projection that declares a budget, measured by the
    /// emitter after the graph is built. Taken once per load and never cached,
    /// for the reason `pin` is, and empty where the projections do not read,
    /// because `taxonomy validate` and `generate` refuse that already. See
    /// [`headwater_check::agent_budget`].
    pub agent_budgets: Vec<headwater_check::agent_budget::Reading>,
    /// The governed scope read against the tree beside the taxonomy, through
    /// the one decision `taxonomy validate` takes, with nothing ignored.
    /// Taken once per load and never cached, for the reason `pin` is, and
    /// taken for a candidate as for a lock, from [`Bound::sources`], so that
    /// both sides of `taxonomy diff` read the scope under one test (#2118).
    /// `None` only where a caller builds a session with no reading, as the
    /// check crate's own tests do. See [`headwater_check::scope_unmatched`].
    pub scope_coverage: Option<headwater_graph::scope::Coverage>,
    /// Whether no tree stands beside the taxonomy, by the test that
    /// [`Session::scope_coverage`] takes, and whatever the scope declares.
    /// A root that holds a taxonomy alone has no corpus root on disk, and
    /// `census.entry.unread` does not read that as a defect (#2117, #1737).
    /// `false` where a caller builds a session with no reading.
    pub tree_absent: bool,
    /// Each pinned corpus export, as the resolver built for it read it: whether
    /// it binds, and why not. Read once per load beside the resolver set and
    /// never cached, for the reason `pin` is. See
    /// [`headwater_check::harvest`].
    pub harvests: Vec<headwater_check::harvest::Harvest>,
    /// Each declared imports snapshot, as the resolver built for it read it:
    /// whether it binds, why not, and each file it holds. Read once per load
    /// beside the resolver set and never cached, for the reason `harvests` is.
    /// See [`headwater_check::import_pin`].
    pub imported: Vec<headwater_check::import_pin::Import>,
    /// The front-matter keys the graph phase reads by name. Held here, and
    /// built once, so the index and the identifier rule read an identifier from
    /// the same key. Two `Config::default()` calls would be two guesses that a
    /// future adopter setting could pull apart.
    pub config: Config,
    /// The identifier claim store, read off the tree beside the corpus rather
    /// than out of it. Held here, and read once, for the reason `config` is:
    /// every verb that runs the checks reads the same store, and two reads
    /// would be two answers that a mint between them could pull apart. See
    /// [`headwater_check::claim`].
    pub claims: headwater_check::claim::Claims,
    /// The resolver set the graph was built with. Held so that `headwater new`
    /// binds an anchor target through the same resolvers the check binds it
    /// with, and the two agree on what a pattern reaches (#1560).
    pub resolvers: Resolvers,
}

/// The engine range the corpus asks for, where this engine is outside it.
///
/// `consumer()` already refused a range this engine cannot read, so a range
/// that reaches here reads, and an error from it would be a second parser
/// disagreeing with the first. It is read as unmet rather than as met, so the
/// disagreement fails a strict run instead of passing it.
pub fn engine_unmet(consumer: &headwater_resolve::package::Consumer) -> Option<&str> {
    let range = consumer.engine.as_deref()?;
    match headwater_resolve::release::satisfies(range, headwater_resolve::release::ENGINE) {
        Ok(true) => None,
        Ok(false) | Err(_) => Some(range),
    }
}

/// The build label the corpus asks for, where `carried` is another one or none.
///
/// `carried` is the label of the engine, `headwater_resolve::release::BUILD_LABEL`
/// for this one. It is an argument so that a test reads both sides without a
/// second build. The comparison is exact.
pub fn build_label_unmet<'a>(
    consumer: &'a headwater_resolve::package::Consumer,
    carried: Option<&str>,
) -> Option<&'a str> {
    consumer
        .engine_label
        .as_deref()
        .filter(|asked| Some(*asked) != carried)
}

/// The version this library was built at.
///
/// `headwater-cli` holds its own version equal to this one in a test, so no
/// binary links a library of another version (#1959).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The headline of a refusal of one declaration block, `what` naming it.
///
/// One copy of the sentence, because the binary refuses a declaration block
/// in places that are not a load as well.
pub fn did_not_read(what: &str) -> String {
    format!("{what} did not read, so no run is possible")
}

/// Why one load of a corpus produced no session.
///
/// One variant for each refusal the load reaches, so a caller tells them apart
/// without reading text. The text is plain: [`LoadError::headline`] and
/// [`LoadError::detail`], with no color and no stream. The binary paints and
/// prints it, and an in-process caller reports it on its own channel.
///
/// A refusal that comes after the consumer declaration read carries the engine
/// range the corpus asks for, where this engine is outside it, and the build
/// label, where this engine carries another or none. The binary says so before it prints the refusal, as it did when the load printed both.
#[derive(Debug)]
pub enum LoadError {
    /// `.headwater/taxonomy.lock` did not read.
    Lock(headwater_lock::LockError),
    /// `.headwater/taxonomy.yml` did not read.
    Consumer(Vec<headwater_resolve::ResolveError>),
    /// A declaration block of the taxonomy in the lock did not read. `what`
    /// names the block.
    Declaration {
        /// The block, as the headline names it.
        what: &'static str,
        /// What the block's reader refused, one error per line.
        errors: Vec<DeclarationError>,
        /// The range the corpus asks for, where this engine is outside it.
        engine_unmet: Option<String>,
        /// The build label the corpus asks for, where this engine has another
        /// or none.
        build_label_unmet: Option<String>,
    },
    /// Two resolvers carry one name.
    AmbiguousResolvers {
        /// What the resolver set said.
        why: String,
        /// The range the corpus asks for, where this engine is outside it.
        engine_unmet: Option<String>,
        /// The build label the corpus asks for, where this engine has another
        /// or none.
        build_label_unmet: Option<String>,
    },
    /// The `imports` block did not read.
    Imports {
        /// What the reader said.
        why: String,
        /// The range the corpus asks for, where this engine is outside it.
        engine_unmet: Option<String>,
        /// The build label the corpus asks for, where this engine has another
        /// or none.
        build_label_unmet: Option<String>,
    },
    /// The `harvests` block of pinned exports did not read.
    Harvests {
        /// What the reader said.
        why: String,
        /// The range the corpus asks for, where this engine is outside it.
        engine_unmet: Option<String>,
        /// The build label the corpus asks for, where this engine has another
        /// or none.
        build_label_unmet: Option<String>,
    },
}

impl LoadError {
    /// One line that says what did not read.
    pub fn headline(&self) -> String {
        match self {
            LoadError::Lock(error) => format!("{error}"),
            LoadError::Consumer(_) => "the consumer declaration did not read".to_string(),
            LoadError::Declaration { what, .. } => did_not_read(what),
            LoadError::AmbiguousResolvers { .. } => "the resolver set is ambiguous".to_string(),
            LoadError::Imports { .. } => "the import declarations did not read".to_string(),
            LoadError::Harvests { .. } => "the pinned export declarations did not read".to_string(),
        }
    }

    /// What the reader said under the headline, and nothing for a lock,
    /// whose headline is the whole of it.
    pub fn detail(&self) -> String {
        match self {
            LoadError::Lock(_) => String::new(),
            LoadError::Consumer(errors) => headwater_resolve::render_errors(errors),
            LoadError::Declaration { errors, .. } => {
                errors.iter().map(|error| format!("{error}\n")).collect()
            }
            LoadError::AmbiguousResolvers { why, .. }
            | LoadError::Imports { why, .. }
            | LoadError::Harvests { why, .. } => why.clone(),
        }
    }

    /// The range the corpus asks for, where this engine is outside it. `None`
    /// for a refusal that came before the consumer declaration read.
    pub fn engine_unmet(&self) -> Option<&str> {
        match self {
            LoadError::Lock(_) | LoadError::Consumer(_) => None,
            LoadError::Declaration { engine_unmet, .. }
            | LoadError::AmbiguousResolvers { engine_unmet, .. }
            | LoadError::Imports { engine_unmet, .. }
            | LoadError::Harvests { engine_unmet, .. } => engine_unmet.as_deref(),
        }
    }

    /// The build label the corpus asks for, where this engine has another or
    /// none. `None` wherever [`LoadError::engine_unmet`] can never hold a range.
    pub fn build_label_unmet(&self) -> Option<&str> {
        match self {
            LoadError::Lock(_) | LoadError::Consumer(_) => None,
            LoadError::Declaration {
                build_label_unmet, ..
            }
            | LoadError::AmbiguousResolvers {
                build_label_unmet, ..
            }
            | LoadError::Imports {
                build_label_unmet, ..
            }
            | LoadError::Harvests {
                build_label_unmet, ..
            } => build_label_unmet.as_deref(),
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let detail = self.detail();
        match detail.is_empty() {
            true => write!(f, "{}", self.headline()),
            false => write!(f, "{}\n{}", self.headline(), detail.trim_end()),
        }
    }
}

impl std::error::Error for LoadError {}

impl Session {
    /// Phase A, once, for every verb that reads a corpus.
    ///
    /// The taxonomy comes from the lock and the corpus block comes from the
    /// consumer declaration. The two are different questions: the lock says what
    /// the schema is, and `corpus:` says what to walk.
    /// [The assurance model](../../../../docs/spec/assurance-model.md#a-verdict-is-about-one-state-of-the-corpus)
    /// keeps them apart too, because a run reports "The corpus tree, the taxonomy
    /// lock hash" as two facts.
    ///
    /// One function rather than one per verb. A read that walked a different tree
    /// from the one `check` walks would answer about a corpus no run evaluated, and
    /// nothing in either report would say so.
    pub fn open(root: &Path) -> Result<Session, LoadError> {
        let lock = headwater_lock::at(root).map_err(LoadError::Lock)?;
        Session::against(root, Bound::of(lock))
    }

    /// The same load, reading each Markdown file only to the end of its front
    /// matter, for `headwater route` (#2225).
    ///
    /// The walk, the exclusions, the classification and the graph build are
    /// the ones [`Session::open`] runs, for the reason it gives: a route about
    /// a different tree would answer about a corpus no run evaluated. What
    /// differs is what is read. No body is read, no row records a digest, and
    /// the readings that only the checks take are not taken. See
    /// [`census::Depth::FrontMatter`] for the one outcome that differs.
    ///
    /// It returns a [`FrontMatterSession`] and not a [`Session`], because a
    /// row with no digest under a check run would put no content hash in a
    /// cache key or a read set, and the type is what keeps one out.
    pub fn open_front_matter(root: &Path) -> Result<FrontMatterSession, LoadError> {
        let lock = headwater_lock::at(root).map_err(LoadError::Lock)?;
        Session::load(root, Bound::of(lock), census::Depth::FrontMatter)
            .map(|session| FrontMatterSession { session })
    }

    /// The same load, against a taxonomy the caller already holds.
    ///
    /// One function rather than one per source of a taxonomy. `taxonomy diff` runs
    /// this twice over one tree, and a second walker built for the candidate would
    /// answer about a corpus that no run of `headwater check` evaluates.
    pub fn against(root: &Path, bound: Bound) -> Result<Session, LoadError> {
        Session::load(root, bound, census::Depth::Full)
    }

    /// The one load, at a depth. Private, because a session at front-matter
    /// depth leaves the API only as a [`FrontMatterSession`].
    fn load(root: &Path, bound: Bound, depth: census::Depth) -> Result<Session, LoadError> {
        let full = depth == census::Depth::Full;
        let consumer = headwater_resolve::package::consumer(root).map_err(LoadError::Consumer)?;
        // Read here, on every open, and carried by every refusal below. The
        // binary says it once per process, and a caller that opens many
        // sessions reads it on each (#1959).
        let unmet = engine_unmet(&consumer).map(str::to_string);
        let label = build_label_unmet(&consumer, headwater_resolve::release::BUILD_LABEL)
            .map(str::to_string);
        let declaration =
            |what: &'static str, errors: Vec<DeclarationError>| LoadError::Declaration {
                what,
                errors,
                engine_unmet: unmet.clone(),
                build_label_unmet: label.clone(),
            };
        let ambiguous = |why: String| LoadError::AmbiguousResolvers {
            why,
            engine_unmet: unmet.clone(),
            build_label_unmet: label.clone(),
        };
        let corpus = Corpus::declared(root, &consumer.corpus_roots, &consumer.exclusions)
            .identified(consumer.corpus_root_ids.clone())
            .sited(consumer.sites.clone());
        let resolved = &bound.taxonomy;
        let taxonomy =
            Taxonomy::read(resolved).map_err(|errors| declaration("the taxonomy", errors))?;
        let relations = Declarations::read(resolved)
            .map_err(|errors| declaration("the relation declarations", errors))?;
        let mut register = Register::read(resolved)
            .map_err(|errors| declaration("the obligations and controls", errors))?;
        let shape = Shape::read(resolved)
            .map_err(|errors| declaration("the facet and kind declarations", errors))?;

        // The resolver set, in the one place every verb that builds a graph reaches
        // it. `Resolvers::over` builds what a corpus supplies, and `with` adds what
        // it cannot: `headwater-check` owns the rule list and `headwater-import`
        // reads a committed snapshot, and both crates depend on `headwater-graph`,
        // so the graph crate can name neither resolver and this is where they meet.
        // A repository that declares no import adds nothing beyond the rules and the
        // set is what it was.
        let mut resolvers = Resolvers::over(&corpus)
            .with(Box::new(headwater_check::anchors::Rules::shipped()))
            .map_err(ambiguous)?;
        let imports = headwater_import::declared(root).map_err(|why| LoadError::Imports {
            why,
            engine_unmet: unmet.clone(),
            build_label_unmet: label.clone(),
        })?;
        let snapshots = headwater_import::anchors::over(root, &imports);
        let imported = headwater_import::anchors::readings(root, &imports, &snapshots);
        for items in snapshots {
            resolvers = resolvers.with(Box::new(items)).map_err(ambiguous)?;
        }
        // One resolver per pinned corpus export (#1233), in the same shape as the
        // imports above. Each pin names its own resolver, so an anchor into one
        // repository is looked up in that repository's export and in no other.
        let entries =
            headwater_import::harvest::entries(root).map_err(|why| LoadError::Harvests {
                why,
                engine_unmet: unmet.clone(),
                build_label_unmet: label.clone(),
            })?;
        let harvests = entries.pins;
        // What each pin read, kept beside the resolvers so the check layer can
        // name a pin that did not read whether or not an anchor reaches it.
        let exports = headwater_import::harvest::over(root, &harvests);
        let mut harvested = headwater_import::harvest::readings(root, &harvests, &exports);
        for export in exports {
            resolvers = resolvers.with(Box::new(export)).map_err(ambiguous)?;
        }
        // One resolver per live entry (HW-DR-0127, #2219), after the pins.
        // Each binds from the lock of its sibling corpus alone, so this load
        // reads no document of a sibling. The reading it leaves for the check
        // layer carries the derivation of the named export, and only a run of
        // the checks calls it. See [`live`].
        for (sibling, reading) in live::over(root, &entries.live) {
            resolvers = resolvers.with(Box::new(sibling)).map_err(ambiguous)?;
            harvested.push(reading);
        }

        // `comment-scan`: registered only where a declared anchor kind names it and
        // carries a pattern. HW-DR-0073 ruling 4 puts that pattern in the overlay
        // rather than in this binary, so a corpus that declares neither ends up
        // with the same two resolvers it had before this branch existed, and
        // `headwater_graph::anchors::CommentScan`'s own doc comment states why the
        // claim store rather than the graph answers what is minted.
        if let Some(pattern) = relations
            .anchors
            .iter()
            .find(|anchor| anchor.resolver == "comment-scan")
            .and_then(|anchor| anchor.pattern.clone())
        {
            let minted = headwater_graph::anchors::CommentScan::claimed(root);
            resolvers = resolvers
                .with(Box::new(headwater_graph::anchors::CommentScan::new(
                    root, pattern, minted,
                )))
                .map_err(ambiguous)?;
        }

        let mut census = census::take_at(&corpus, &taxonomy, depth);
        // An untyped file with a known kind names the facets its author must
        // write, to type it in place (#1984). The shape is the one reader of
        // what a kind requires, and the census sits below it. The taxonomy
        // says what the place of the file gives (#2983).
        census.owe(&taxonomy, |kind| shape.required_facets(kind));
        // HW-DR-0084: the paths a language regime lists outside the corpus root,
        // read into a list beside the rows and never into them.
        census.outside = headwater_census::outside::take(&corpus, &shape.outside_root());
        // The facet that lists former identifiers is found by its role and never
        // by a name written here (#2025), as an emitter finds a heading.
        let config = Config {
            former_identifier_facet: shape
                .facet_in_role("former_identifier")
                .map(|facet| facet.name.clone()),
            // Which `id` values are this corpus's identifiers (HW-DR-0166).
            // Left at `None`, every `id` counts and another tool's `index`
            // is a clash.
            claims: Some(shape.claims()),
            ..Config::default()
        };
        let graph = Graph::build(&census, &relations, &resolvers, &corpus, &config);
        // The governed scope against the tree, through the session's own
        // resolvers so the walks the graph build took are reused (#2099). The
        // sources are the paths the lock records, which a candidate carries
        // too, so it takes the reading against the same tree (#2118). A
        // package manifest at the root that does not read names no directory
        // here, because `taxonomy validate` refuses it. Nothing is ignored,
        // because the check layer (docs/spec/check-layer.md) keeps every
        // version control command off the check loop.
        // This reading, the lock against its sources and the agent budgets
        // below are read by the checks alone, so a front-matter session,
        // which runs none, takes none of them (#2225).
        let own = headwater_resolve::package::manifest_at(&corpus.base)
            .map(|manifest| headwater_resolve::package::content_roots(&manifest))
            .unwrap_or_default();
        let tree_absent = full
            && headwater_graph::scope::tree_directories(
                &corpus.base,
                &bound.sources,
                &own,
                &headwater_graph::scope::Ignored::default(),
            )
            .is_empty();
        let scope_coverage = full.then(|| {
            headwater_graph::scope::Scope::declared(&relations).coverage(
                &resolvers,
                &corpus.base,
                &bound.sources,
                &own,
                headwater_graph::scope::Ignored::default(),
            )
        });
        let pin = headwater_check::pin::Pin::read(root, &consumer);
        // Where each control came from, so a control the vendored package
        // declares and this engine cannot run names the package's range and
        // this engine's version (#2228). The checks alone read it.
        if full {
            register.provenance = headwater_check::register::Provenance::read(
                root,
                &consumer,
                headwater_resolve::release::ENGINE,
            );
        }
        let lock_stale = bound.lock.as_ref().filter(|_| full).and_then(|lock| {
            let recorded: Vec<(String, String)> = lock
                .sources
                .iter()
                .map(|source| (source.path.clone(), source.digest.clone()))
                .collect();
            headwater_check::lock_stale::Stale::read(
                root,
                &consumer,
                &lock.package,
                &lock.version,
                &recorded,
                headwater_check::lock_stale::Recorded {
                    roots: lock.roots(),
                    namespace: lock.corpus_namespace.as_deref(),
                    harness: lock.harness.as_deref(),
                },
            )
        });
        let mut session = Session {
            lock_at: bound
                .lock
                .is_some()
                .then(|| root.join(headwater_lock::LOCK)),
            bound,
            pin,
            lock_stale,
            prefix: String::new(),
            agent_budgets: Vec::new(),
            scope_coverage,
            tree_absent,
            harvests: harvested,
            imported,
            consumer,
            census,
            graph,
            shape,
            taxonomy,
            relations,
            register,
            observations: headwater_check::Observations::at(root),
            config,
            claims: headwater_check::claim::Claims::at(root),
            resolvers,
        };
        // The emitter measures a rule file against the surface, so the reading
        // waits for the graph. The check crate cannot take it, because the
        // generator depends on it (#2090).
        //
        // A root in a subfolder writes its rule files at the top level of its
        // work tree, so the census reads the marked files there as well, and
        // the reading measures the bytes the plan writes (HW-DR-0128). A
        // front-matter session takes neither, so it asks git for no prefix
        // (#2225).
        if full {
            session.agent_budgets =
                match headwater_generate::Projections::read(&session.bound.taxonomy) {
                    Ok(projections) => {
                        if projections.declares_agent_rules() || below_a_work_tree(root) {
                            session.prefix = headwater_vcs::show_prefix(root).unwrap_or_default();
                            let nested = headwater_census::harness::nested(root, &session.prefix);
                            let outside = &mut session.census.marked_outside;
                            outside.extend(nested);
                            outside.sort_by(|a, b| a.path.cmp(&b.path));
                            outside.dedup_by(|a, b| a.path == b.path);
                        }
                        let projections = projections.under(session.prefix.clone());
                        headwater_generate::agent_rules::readings(
                            &session.surface(),
                            &session.census,
                            &projections,
                        )
                    }
                    Err(_) => Vec::new(),
                };
        }
        Ok(session)
    }

    /// This session with each leftover `AGENTS.md` outside the corpus root in
    /// its census, for a verb that reports the orphans of a projection plan
    /// (HW-DR-0140, #2524).
    ///
    /// The walk lists every directory of the work tree, and no rule of the
    /// check layer reads its answer. So [`Session::open`] does not run it, and
    /// `headwater generate` and `headwater conformance` ask for it here. A plan
    /// over a session that did not ask names no such file as an orphan.
    ///
    /// It asks git once for what it ignores, and it lists no ignored
    /// directory. Outside a git work tree nothing is ignored. A load for the
    /// checks must not call this, because [the check layer](../../../../docs/spec/check-layer.md)
    /// keeps every version control command off the check loop.
    pub fn with_directory_files(mut self, root: &Path) -> Session {
        let corpus = Corpus::rooted(root, &self.consumer.corpus_roots);
        let ignored = headwater_graph::scope::Ignored::read(&corpus.base);
        let outside = &mut self.census.marked_outside;
        outside.extend(headwater_census::harness::directory_files(
            &corpus,
            &|path| ignored.covers(path),
        ));
        outside.sort_by(|a, b| a.path.cmp(&b.path));
        // An `AGENTS.md` in a rule directory is in both lists.
        outside.dedup_by(|a, b| a.path == b.path);
        self
    }

    /// The engine range this corpus asks for, where this engine is outside it.
    ///
    /// Read off the consumer declaration this session holds, on every call.
    /// Nothing here says it once per process: the binary does, and a caller
    /// that opens many sessions reads it on each.
    pub fn engine_unmet(&self) -> Option<&str> {
        engine_unmet(&self.consumer)
    }

    /// The build label this corpus asks for, where this engine has another or
    /// none. Read on every call, as [`Session::engine_unmet`] is.
    pub fn build_label_unmet(&self) -> Option<&str> {
        build_label_unmet(&self.consumer, headwater_resolve::release::BUILD_LABEL)
    }
}

impl Session {
    /// What a run of the checks is held against. One constructor, because a
    /// second one is where two runs over one tree start to differ, and
    /// `check --fix` runs the checks twice on purpose.
    pub fn declared(&self) -> Declared<'_> {
        Declared {
            lock: &self.bound.digest,
            taxonomy: &self.taxonomy,
            shape: &self.shape,
            relations: &self.relations,
            config: &self.config,
            register: &self.register,
            observations: &self.observations,
            pin: Some(&self.pin),
            lock_stale: self.lock_stale.as_ref(),
            agent_budgets: &self.agent_budgets,
            scope_coverage: self.scope_coverage.as_ref(),
            harvests: &self.harvests,
            imports: &self.imported,
            adoption: self.bound.adoption.as_ref(),
            source: &self.bound.source,
        }
    }

    pub fn surface(&self) -> Surface<'_> {
        Surface::over(
            &self.census,
            &self.graph,
            &self.shape,
            &self.taxonomy,
            &self.relations,
            &self.config,
        )
    }

    /// What the corpus descriptor states about this repository.
    ///
    /// Assembled here because this is where the lock and the consumer
    /// declaration are both in hand, and passed to the generator as strings so
    /// that the generator keeps no dependency on either crate.
    /// The two inputs a `probe_result` projection is generated from.
    ///
    /// Read here and not inside the generator, because that crate opens no file
    /// of its own: one plan over one tree holds one set of bytes, and a
    /// generator that read the disk could not promise that.
    ///
    /// Each of the three ways this returns less than everything is a state the
    /// projection reports rather than works around. A corpus with no budget
    /// declaration composes no selection, because the selection a transcript is
    /// graded against is the one the plan composed. A transcript this walk
    /// cannot read supplies no source. A corpus that holds no transcript
    /// supplies nothing at all, which this repository was until 2026-09-09 and
    /// is no longer: it holds one transcript, which a confirmation refuses.
    ///
    /// # The tier below prices a run that already happened, so it reaches
    /// nothing
    ///
    /// `Plan::over` takes a tier and this one is fixed. The tier decides the
    /// arms, the repetitions and the ceiling, and it never filters the
    /// selection, so the probes composed under `regression` are the probes
    /// composed under `campaign`. What a tier can change is a refusal, and the
    /// three refusals it reaches are the three about cost — which
    /// [`headwater_probe::plan::Refusal::stops_a_grade`] drops, because a grade
    /// of a recorded run spends nothing. So a transcript that recorded a
    /// campaign run is graded against the same probes as one that recorded a
    /// regression run, and the fixed tier here states no fact about either.
    pub fn runs(&self, root: &Path) -> headwater_generate::Runs {
        let mut runs = headwater_generate::Runs::default();
        runs.observations = self.observations.clone();
        for row in &self.census.rows {
            let headwater_census::census::Outcome::Typed { kind, .. } = &row.outcome else {
                continue;
            };
            if kind != headwater_probe::intake::KIND {
                continue;
            }
            if let Ok(source) = std::fs::read_to_string(root.join(&row.path)) {
                runs.transcripts.push(headwater_generate::Transcript {
                    path: row.path.clone(),
                    source,
                });
            }
        }
        let Ok(declaration) = std::fs::read_to_string(root.join(headwater_probe::budget::PATH))
        else {
            return runs;
        };
        let Ok(budgets) = headwater_probe::Budgets::read(&declaration) else {
            return runs;
        };
        runs.graded_against(&headwater_probe::Plan::over(
            &self.census,
            &self.graph,
            &self.config,
            &self.shape,
            &budgets,
            &self.bound.digest,
            headwater_probe::Tier::Regression,
            &headwater_probe::plan::Narrowing::default(),
        ));
        runs
    }

    /// The `projections` of the lock this session bound, for a root at
    /// [`Session::prefix`], which every plan and the claim set read so that
    /// each places a rule file where `generate` writes it (HW-DR-0128). They
    /// also carry whether this repository commits its corpus descriptor, which
    /// the consumer declaration states and the lock does not (#2578), and the
    /// generated files that it states another repository delivered (#2557), and
    /// the place of its overlay (#2759).
    pub fn projections(
        &self,
    ) -> Result<headwater_generate::Projections, Vec<headwater_census::shelves::DeclarationError>>
    {
        headwater_generate::Projections::read(&self.bound.taxonomy).map(|projections| {
            projections
                .under(self.prefix.clone())
                .with_descriptor_committed(self.consumer.descriptor_committed)
                .with_delivered(self.consumer.delivered.clone())
                .with_overlay(headwater_resolve::declared_overlay::Place::of(
                    self.consumer.overlay.as_ref(),
                ))
        })
    }

    pub fn identity(&self) -> headwater_generate::Identity {
        headwater_generate::Identity {
            corpus_roots: self.consumer.corpus_roots.clone(),
            exclusions: self.consumer.exclusions.clone(),
            sites: self.consumer.sites.clone(),
            package: self.bound.package.clone(),
            version: self.bound.version.clone(),
            lock: self.bound.digest.clone(),
            lock_file: self.lock_file(),
        }
    }

    /// The digest of the bytes of the lock file this session bound, as
    /// `sha256:<hex>`, which an export states as `source.lock` (#2221).
    /// `None` for a candidate, and where the file no longer reads.
    pub fn lock_file(&self) -> Option<String> {
        let bytes = std::fs::read(self.lock_at.as_deref()?).ok()?;
        Some(headwater_hash::digest(&bytes))
    }

    /// What `headwater export` states about the corpus it exports: the lock,
    /// and the commit where the work tree under `root` is at one (#2221).
    /// This is the one place a verb asks git for a commit.
    pub fn export_source(&self, root: &Path) -> headwater_generate::export::Source {
        use headwater_generate::export::{Source, Stated};
        Source::of_lock(
            self.lock_file(),
            match headwater_vcs::head(root) {
                Ok(commit) => Stated::Is(commit),
                Err(why) => Stated::Absent(why),
            },
        )
    }

    /// The check cache of one run over this corpus, or none for
    /// `--no-cache`, and the one place this binary builds a cache.
    ///
    /// It reads the lock digest from the taxonomy this run bound, and
    /// `Cache::compiled` reads the rule set the binary compiles, so no caller
    /// passes either key input and no call site can freeze one (HW-OBL-0208).
    /// `check` and `check --fix` both come here, so `tests/cache_key.rs`,
    /// which holds the report run, holds the fix run as well, and
    /// `tests/wiring.rs` holds that no other source names a constructor of
    /// the check cache but `Cache::disabled`.
    pub fn cache(&self, root: &Path, cached: bool) -> Cache {
        match cached {
            true => Cache::compiled(root, &self.bound.digest),
            false => Cache::disabled(),
        }
    }

    /// One run of the check layer over this corpus, and the only call of
    /// `headwater_check::run` in this binary.
    ///
    /// Every verb that checks goes through here, so every one of them takes
    /// the orphans [`Session::check_context`] adds, and one test of any verb
    /// holds the wiring of all of them (#1137). `declared` is a parameter
    /// because `infer` names the lock file as its source where the others
    /// name the declaration.
    pub fn check(
        &self,
        root: &Path,
        declared: &Declared<'_>,
        ctx: &Context,
        cache: &mut Cache,
    ) -> headwater_check::Run {
        let ctx = self.check_context(ctx.clone(), root);
        headwater_check::phase::mark("context");
        headwater_check::run(
            &self.census,
            &self.graph,
            declared,
            &self.claims,
            &ctx,
            cache,
        )
    }

    /// The context a check run over this corpus takes, told which marked files
    /// no projection declaration can write (HW-OBL-0038), and which marked
    /// files the projection plan claims no output for (#1137).
    ///
    /// Every call of `headwater_check::run` in this binary goes through here,
    /// because the check crate cannot read the projections itself: the
    /// generate crate depends on it.
    ///
    /// The first set is computed on every run. It reads the declarations, the
    /// census and the shelves and renders nothing, so it costs a check run
    /// almost nothing: `headwater_generate::unclaimed` says what it decides.
    ///
    /// The second set needs the plan, which renders every output and costs
    /// several times the cached check it feeds. So it is built only where the
    /// one rule that reads it can fire, which is a taxonomy with two setter
    /// relations that name two states.
    ///
    /// A taxonomy whose projections do not read gets an empty first set and
    /// no second set, because `headwater generate` reports that failure itself
    /// and a check that refused over it would report it a second time. The set
    /// is empty and not absent so that the rule keeps its instance: `taxonomy
    /// diff` compares two sides of one corpus, and a release whose projections
    /// stopped reading would otherwise also break `consequence` for the one
    /// cause that `projection` already reports as not measured
    /// (`a_projection_declaration_the_generator_refuses_does_not_measure_projection`).
    /// `taxonomy resolve` refuses to write a lock whose projections do not
    /// read, but an engine from before the refusal can have written one. The
    /// `check` verb reports that lock itself, outside this context (#2548).
    pub fn check_context(&self, ctx: Context, root: &Path) -> Context {
        // Whether a tree stands beside the taxonomy, for the one rule that
        // reads a missing corpus root (#1737).
        let ctx = ctx.with_tree_absent(self.tree_absent);
        // Every corpus of the repository, for the two rules that compare
        // them (HW-DR-0127). This is the one caller of the search on the way
        // to a check, so `route` and `explain` run none.
        let ctx = match corpora::search(root, &self.bound.taxonomy) {
            Some(found) => ctx.with_corpora(found),
            None => ctx,
        };
        let Ok(projections) = self.projections() else {
            return ctx.with_unclaimed(std::collections::BTreeMap::new());
        };
        let ctx = ctx.with_unclaimed(
            headwater_generate::unclaimed::unclaimed(&self.surface(), &self.census, &projections)
                .into_iter()
                .map(|unclaimed| (unclaimed.path, unclaimed.kind))
                .collect(),
        );
        // The regions a projection fills, which no document rule reads
        // (HW-DR-0181). From the declarations, so a marker no declaration
        // names is prose that every rule reads.
        let mut regions: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for declaration in &projections.declared {
            if let Some(region) = &declaration.region {
                regions
                    .entry(declaration.output.clone())
                    .or_default()
                    .push(region.clone());
            }
        }
        let ctx = ctx.with_regions(regions);
        if !headwater_check::state_set_twice::StateSetTwice::over(&self.relations, &self.shape)
            .can_clash()
        {
            return ctx;
        }
        match plan_of(root, self, &self.identity()) {
            Ok(plan) => ctx.with_orphaned(
                plan.orphaned
                    .into_iter()
                    .map(|orphaned| orphaned.path)
                    .collect(),
            ),
            Err(_) => ctx,
        }
    }
}

/// A load of a corpus at front-matter depth, for `headwater route` (#2225).
///
/// It offers what a route reads, the query surface and the consumer
/// declaration, and nothing a check run reads. Its rows carry no digest and
/// its documents carry no body, so a check over it would key its cache and
/// record its read set on nothing, and report a verdict about bytes it never
/// read. The session it holds is private for that reason: no caller outside
/// this crate can reach [`Session::check_context`] or [`Session::declared`]
/// through it.
///
/// The failing fixture of that rule is a program that must not compile, as in
/// `headwater_check::scope`. Stable rustdoc does not check the error code, so
/// the block has a twin that compiles, and the two differ only in the line
/// that reaches for the check context:
///
/// ```compile_fail
/// fn run(root: &std::path::Path, ctx: headwater_check::Context) {
///     let loaded = headwater_api::Session::open_front_matter(root).expect("it loads");
///     let _ = loaded.session.check_context(ctx, root);
/// }
/// ```
///
/// ```
/// fn run(root: &std::path::Path, ctx: headwater_check::Context) {
///     let loaded = headwater_api::Session::open_front_matter(root).expect("it loads");
///     let _ = (loaded.surface(), ctx);
/// }
/// ```
pub struct FrontMatterSession {
    session: Session,
}

impl FrontMatterSession {
    /// The query surface over this load, as [`Session::surface`] gives it.
    pub fn surface(&self) -> Surface<'_> {
        self.session.surface()
    }

    /// What this repository takes and what it walks.
    pub fn consumer(&self) -> &headwater_resolve::package::Consumer {
        &self.session.consumer
    }

    /// The census this load took, with no digest on any row.
    pub fn census(&self) -> &census::Census {
        &self.session.census
    }

    /// See [`Session::engine_unmet`].
    pub fn engine_unmet(&self) -> Option<&str> {
        self.session.engine_unmet()
    }

    /// See [`Session::build_label_unmet`].
    pub fn build_label_unmet(&self) -> Option<&str> {
        self.session.build_label_unmet()
    }
}

/// One walk of the corpus for `headwater mcp`, owned, so that a refresh can
/// replace it whole (#2195).
///
/// [`headwater_query::mcp::Server`] borrows what a load produced, and a session
/// that walks again needs something that owns the load. This is that owner:
/// the load, the check context taken over it, and the paths beside the corpus
/// root that the load read. The clock and the write class arrive from the
/// caller, because they are decided once for the life of the server and not
/// once for each walk.
pub struct McpWalk<'w> {
    loaded: Session,
    root: &'w Path,
    now: Context,
    writing: Option<headwater_query::mcp::Writing<'w>>,
    /// `.headwater`, each pinned export and each imports snapshot, which the
    /// load read beside the corpus root.
    beside: Vec<String>,
}

impl<'w> McpWalk<'w> {
    /// A new load of `root`, at the server's clock.
    pub fn open(
        root: &'w Path,
        ctx: &Context,
        writing: Option<headwater_query::mcp::Writing<'w>>,
    ) -> Result<McpWalk<'w>, LoadError> {
        let loaded = Session::open(root)?;
        Ok(McpWalk::over(loaded, root, ctx, writing))
    }

    /// The walk over a load the caller already holds, which is how the first
    /// walk arrives: the binary prints a refused start-up load itself.
    pub fn over(
        loaded: Session,
        root: &'w Path,
        ctx: &Context,
        writing: Option<headwater_query::mcp::Writing<'w>>,
    ) -> McpWalk<'w> {
        // The `check` tool runs the check layer over this context, so it takes
        // the orphans the plan names on the terms every verb does (#1137).
        let now = loaded.check_context(ctx.clone(), root);
        let mut beside = vec![".headwater".to_string()];
        // Each other corpus of the repository is watched at its `.headwater`
        // directory, where its root is under this one. The stamp is taken
        // over this root, so a corpus beside it, and a repository file above
        // it, are read again at the next walk and not before.
        if let Some(found) = now.corpora() {
            let under = format!("{}/", found.here);
            beside.extend(found.siblings().filter_map(|sibling| {
                match found.here.as_str() {
                    "." => Some(sibling.path.as_str()),
                    _ => sibling.path.strip_prefix(&under),
                }
                .map(|path| format!("{path}/.headwater"))
            }));
        }
        // A pinned export is watched at its path. A live entry is watched at
        // the root of its sibling, where that root is under this one: the
        // stamp is taken over this root, so it cannot see a sibling beside it,
        // and the `check` tool reads such a sibling again on every call.
        beside.extend(
            loaded
                .harvests
                .iter()
                .filter_map(|harvest| match &harvest.live {
                    None => Some(harvest.at.clone()),
                    Some(live) => live.beside.clone(),
                }),
        );
        beside.extend(loaded.imported.iter().map(|import| import.at.clone()));
        McpWalk {
            loaded,
            root,
            now,
            writing,
            beside,
        }
    }
}

impl headwater_query::mcp::Walk for McpWalk<'_> {
    fn view(&self, answer: &mut dyn FnMut(&headwater_query::mcp::Server<'_>)) {
        let loaded = &self.loaded;
        let root = self.root;
        // The `route` tool drops what git ignores, as `headwater route` does,
        // and over the same base, so the tool and the verb answer the same
        // bytes for one task (#1161).
        let ignoring = || headwater_graph::scope::Ignored::read(root);
        answer(&headwater_query::mcp::Server {
            surface: loaded.surface(),
            census: &loaded.census,
            graph: &loaded.graph,
            root,
            corpus_roots: &loaded.consumer.corpus_roots,
            declared: loaded.declared(),
            claims: &loaded.claims,
            ignored: &ignoring,
            package: &loaded.bound.package,
            version: &loaded.bound.version,
            now: self.now.clone(),
            writing: self.writing,
            rerun: headwater_query::mcp::Rerun::Executable,
            watched: headwater_query::mcp::Watched {
                exclusions: &loaded.consumer.exclusions,
                beside: &self.beside,
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A load at front-matter depth takes none of the readings that only the
    /// checks read: the governed scope, the lock against its sources and the
    /// agent budgets (#2225). Each of them reads or renders files a route
    /// never asks about, so taking one would cost the route and change no
    /// answer. A load at full depth of the same tree takes the scope, which
    /// shows that the absence is the depth's and not the tree's.
    #[test]
    fn a_front_matter_load_takes_no_reading_that_only_the_checks_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let shallow = Session::open_front_matter(&root).expect("this repository loads");
        assert!(shallow.session.scope_coverage.is_none());
        assert!(shallow.session.lock_stale.is_none());
        assert!(shallow.session.agent_budgets.is_empty());
        assert!(shallow.census().rows.iter().all(|row| row.digest.is_none()));
        let full = Session::open(&root).expect("this repository loads");
        assert!(full.scope_coverage.is_some());
        assert!(full.lock_stale.is_some());
    }

    /// The identity that a projection states carries each fact of the consumer
    /// declaration and of the lock, and a declared site among them (#2550).
    /// This repository declares no site, so the case adds one to the loaded
    /// declaration through the reader that a load uses.
    #[test]
    fn the_identity_carries_the_declaration_and_the_lock() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut session = Session::open_front_matter(&root)
            .expect("this repository loads")
            .session;
        let corpus = headwater_yaml::load("sites:\n  - root: docs\n    anchors: vitepress\n")
            .expect("the block loads")
            .value
            .as_map()
            .expect("the block is a mapping")
            .clone();
        session.consumer.sites =
            headwater_resolve::sites::read(&corpus, &session.consumer.corpus_roots)
                .expect("the site reads");

        let identity = session.identity();
        assert_eq!(identity.corpus_roots, ["docs"]);
        assert_eq!(identity.exclusions, session.consumer.exclusions);
        assert!(!identity.exclusions.is_empty());
        assert_eq!(identity.sites.len(), 1);
        assert_eq!(identity.sites, session.consumer.sites);
        assert_eq!(identity.package, "headwater/standard");
        assert_eq!(identity.version, session.bound.version);
        assert!(identity.lock.starts_with("sha256:"), "{}", identity.lock);
        assert!(identity.lock_file.is_some());
    }
}
