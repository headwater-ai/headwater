// SPDX-License-Identifier: Apache-2.0
//! The content-addressed cache, and the key that makes it sound.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
//! states the key in one sentence: "the content hashes of the in-scope inputs,
//! the taxonomy lock hash, the check version, and the injected values. A key
//! that omits an input is a correctness bug, not a performance bug." It names
//! the cache a
//! [correctness root](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! as well: "a cache that can change a verdict is a store under another name."
//!
//! So the standing test is a differential rather than a benchmark.
//! `tests/cache.rs` runs one corpus with no cache, cold, and warm, and holds
//! the three renders to each other. `headwater check --no-cache` is the same
//! comparison from outside.
//!
//! # A cache hit is not a fact about the corpus, so no report carries one
//!
//! [The check layer](../../../../docs/spec/check-layer.md) asks a run to record, per document, "which instances were created,
//! which ran, which were served from cache, and which were skipped with a
//! reason". It also fixes the verdict: "same corpus, same lock, same injected
//! clock, byte-identical output". A hit count in the report would satisfy the
//! first ask and break the second. A hit is a function of what is on this
//! machine's disk, and of nothing that fixes the verdict, so two people with
//! one tree would read two reports.
//!
//! The engine keeps the two apart rather than trading them off. The cache
//! accounting is a [`Report`] on the run, and the CLI writes one line of it to
//! standard error, which is not the verdict stream. Standard output carries
//! what the corpus, the lock and the injected values decide, and a cache moves
//! none of them.
//!
//! A cache does not make a run partial either, for the same reason. Every
//! instance is created, every instance has an outcome, and coverage counts what
//! it counted before. That is the whole of what a partial run would have had to
//! decide, and [#58](https://github.com/headwater-ai/headwater/issues/58) found
//! nothing left for one to do. The work a `--changed-only` flag would scope is
//! the work this module already skips, and this module derives what moved from
//! the bytes rather than from a list that a caller supplies.
//!
//! # What the key covers, and the trap in the fourth component
//!
//! Four components, and all four are here. The in-scope inputs arrive as
//! [`Input`]s carrying the census digest of each file. The lock digest is
//! `headwater_lock::digest`, through the caller. The check version is a
//! constant on the scope trait.
//!
//! **The injected values are the fourth component.**
//! [Open obligations](../../../../docs/spec/open-obligations.md)
//! carried the trap that a component with no instance leaves for whoever adds
//! the first one. The clock is that first one. A windowed participation
//! expectation reads `ctx.now`, and a key without it serves yesterday's verdict
//! today. It does so invisibly: the `--no-cache` differential holds one value
//! of the clock on both sides of the comparison.
//!
//! The key carries the clock **exactly when the scope declares it**, and the
//! declaration is the one [`crate::scope`] already enforces on the view. So the
//! date joins the key of an instance that could read it, and stays out of the
//! key of every instance that could not. That is what keeps a warm run warm for
//! the rules no calendar can move. A scope that declares the clock and reaches
//! this function without one is not keyed at all, on the rule the rest of this
//! module follows: fail toward re-running.
//!
//! **The prior version is the second injected value**, and it arrives on the
//! same terms. [The check layer](../../../../docs/spec/check-layer.md): "the content hash of that version joins the cache key
//! like any other input." A key without it would serve the verdict of a run
//! whose change carried a different version of the document. The `--no-cache`
//! differential cannot see that either, because both sides of that comparison
//! hold one change. The three states of the input write three different lines,
//! so an added document, an unchanged one and a modified one never share an
//! entry.
//!
//! Two further components sit in the key that [the check layer](../../../../docs/spec/check-layer.md)'s sentence does not name,
//! and both are identity rather than input. The **rule** and the **target**
//! tell two instances apart that read the same documents. One pair of documents
//! can carry two relations, so their read sets are equal and their results are
//! not.
//!
//! # The sixth component: what a resolver said, for an instance that asked one
//!
//! A read set is a list of corpus paths and their hashes. An **external
//! anchor** names something that is not a corpus path, so no entry of that list
//! moves when the thing an anchor points at moves. The identity does not move
//! either, and that is the part that is easy to miss. A path anchor normalizes
//! to the text its author wrote and an unbound target falls back to that same
//! text, so deleting the file leaves every component of the key where it was. A
//! cached run then reports zero unresolved targets over a tree that an uncached
//! run reports two on, which is
//! [HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md).
//!
//! So an instance whose subject is a resolved target keys on
//! [`headwater_graph::Target::resolution`] beside the identity. Two shapes were
//! candidates: **refuse the key**, and **let the resolver state a digest**.
//! This is the second one at the grain of one anchor. What the run read is the
//! answer a resolver gave about *this* string, rather than the state of a tree
//! that string could have named. The resolvers run in phase A on every run and
//! phase A is never cached, so that answer is already in hand when the key is
//! computed, and it costs nothing to name.
//!
//! **Nothing loses a key over this, and that distinction matters.** Refusing
//! the key is the branch below for an input with no digest, and it makes an
//! instance permanently unkeyed and permanently re-evaluated. This component
//! only ever *divides* a key, so a rule stays as keyed as it was. What changes
//! is that two states of one anchor stop sharing an entry.
//!
//! # The seventh component: whether the rule still exists
//!
//! Every component above is a fact about the corpus, the taxonomy or one
//! anchor. This one is a fact about the binary: which rules `crate::RULES`
//! compiles today. [#855](https://github.com/headwater-ai/headwater/pull/855)
//! added the sixth component and explicitly left this gap open, deferring it
//! to
//! [HW-OBL-0118](../../../../docs/obligations/0118-the-published-read-set-names-no-anchor-so-a-gate-decides-nothing-about-one.md).
//! Without it, a verdict about a `check_rule` anchor keyed before an engine
//! upgrade that added or removed the rule it names survives that upgrade,
//! because the lock did not move and the rule's own `VERSION` is not read for
//! a rule the new binary does not register. A rename is a remove and an add.
//! A rule that stays in the set and changes what it decides is the other
//! failure, and the rule's own `VERSION`, a component of every key, catches
//! that one. This component does not.
//!
//! [`rules_digest`] hashes the sorted, joined text of the compiled rule list,
//! so it changes on an add or a remove and stands still on a reorder: the
//! failure this component exists to close is a rule leaving or entering the
//! set, and the same set in another order in `RULES` is not a
//! different engine. [`Cache::at`] takes it as an argument on the terms `lock`
//! already sets, rather than [`Cache::key`] reading `crate::RULES` itself,
//! because the differential in `tests/cache.rs` has to hold two rule sets in
//! one process and a compiled constant is one array for the life of the
//! binary. A binary has one rule set, so it calls [`Cache::compiled`], which
//! reads [`rules_digest`] itself. A call site then has no rule-set argument
//! to freeze. `crates/cli/tests/wiring.rs` holds that no source outside this
//! crate calls `Cache::at` or names `rules_digest`, and that this type has no
//! constructor that it does not know.
//!
//! # Why a skipped instance is never stored
//!
//! A cache holds verdicts. [`Outcome::Skipped`] is the statement that no
//! verdict was reached, and [the assurance model](../../../../docs/spec/assurance-model.md) wants the reason visible on every run. So
//! the engine decides a skip again each time. That costs one evaluation, and it
//! can never serve a stale reason from a disk.
//!
//! # Failing toward re-running
//!
//! [The check layer](../../../../docs/spec/check-layer.md): "a false invalidation costs one run. A false survival ships an
//! invalid corpus with a green report." Every doubtful case here takes the
//! first cost. An input with no digest is not keyed. A record this engine
//! cannot read is a miss. A cache file that will not parse is an empty cache.
//! None of them is an error, and none of them can change a verdict.

use crate::change::{Prior, Stated};
use crate::context::Date;
use crate::finding::{Finding, Severity};
use crate::instance::{Input, Outcome};
use crate::patch::Patch;
use crate::scope::{Grain, Scope};
use headwater_hash::Hasher;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Where a repository keeps the cache, beside the lock that keys it.
pub const CACHE: &str = ".headwater/cache/checks";

/// The format of the cache file. A reader that meets a later one starts empty
/// rather than guessing, which costs one full run.
///
/// Edition 2 carries the patch. A finding without its patch is a finding that
/// `check --fix` would not act on, so a warm run and a cold one would write
/// different files. That is the cache changing a result, one layer out from the
/// verdict the differential in `tests/cache.rs` holds.
pub const FORMAT: &str = "headwater check cache 2";

/// The identity of the compiled rule set: a digest that changes if and only if
/// [`crate::RULES`] changes which rules it holds, and stays put when the same
/// set is only reordered. See the module doc's seventh component.
///
/// This is the one reader of `crate::RULES` for this purpose. [`Cache::at`]
/// takes the string it returns as an argument, the same way it takes `lock`,
/// so [`Cache::key`] never reads the constant itself.
pub fn rules_digest() -> String {
    digest_of(&crate::RULES)
}

/// [`rules_digest`], over an explicit slice rather than the compiled
/// constant, so the hashing rule — membership, not order, and no collision
/// between two rule sets that share a boundary — is a unit test rather than a
/// fact taken on faith about a list this crate cannot change at test time.
fn digest_of(rules: &[&str]) -> String {
    let mut sorted: Vec<&str> = rules.to_vec();
    sorted.sort_unstable();
    let mut text = String::new();
    for rule in sorted {
        text.push_str(rule);
        text.push('\n');
    }
    headwater_hash::hex(text.as_bytes())
}

/// What a run did with its cache.
///
/// No render prints this. See the module comment: it is a fact about a disk,
/// and the verdict is a fact about a corpus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Instances whose outcome came from the cache.
    pub hits: usize,
    /// Instances that were keyed and evaluated.
    pub misses: usize,
    /// Instances that no key covers, so they are evaluated on every run. An
    /// input with no content hash is the case, and a skipped outcome is the
    /// other.
    pub unkeyed: usize,
}

impl Report {
    /// The one line the CLI writes to standard error.
    pub fn render(&self) -> String {
        format!(
            "{} served from cache, {} evaluated, {} not keyed\n",
            self.hits, self.misses, self.unkeyed
        )
    }
}

/// The cache of one run.
#[derive(Clone, Debug)]
pub struct Cache {
    /// The lock digest every key carries, and `None` when this cache is off.
    /// A cache with no lock cannot key anything, which is what makes
    /// `--no-cache` a path that computes no key rather than one that computes
    /// a key and ignores it.
    lock: Option<String>,
    /// The identity of the compiled rule set, on the same terms as `lock`:
    /// a fact this cache was built with rather than a fact `key` reaches out
    /// for. See [`rules_digest`] and the module doc's seventh component.
    /// Empty and unused when `lock` is `None`.
    rules: String,
    /// What was on disk when the run started.
    found: BTreeMap<String, String>,
    /// What this run keyed, and the only thing [`Cache::write`] writes. So the
    /// file is a function of the corpus rather than a pile that grows: an
    /// entry for an instance that no longer exists is dropped by not being
    /// used.
    used: BTreeMap<String, String>,
    report: Report,
    /// The digest state after the first lines of a key, for each rule,
    /// version and scope this run has keyed (#1968).
    ///
    /// Those lines name the lock, the rule set, the rule, its version and its
    /// scope, and nothing about the instance. `lock` and `rules` are fixed for
    /// the life of a cache, so the other three are every value the lines
    /// hold, and the memo is keyed on all three. A memo keyed on fewer would
    /// serve one rule's first lines to another, which is the key that omits
    /// an input. [`Cache::key`] clones the state and feeds the rest, so the
    /// bytes hashed are the bytes they were before the memo, and a cache that
    /// an older engine wrote is served in full.
    prefixes: HashMap<(&'static str, u32, Scope), Hasher>,
    /// The prior findings of the rules a control spares `existing` for, and
    /// `None` where no control does. It keys nothing and is never written: it
    /// rides here because the cache is the one value every document-scoped
    /// instance is handed by mutable reference (#2103). See
    /// [`crate::existing`].
    existing: Option<crate::existing::Pass>,
}

impl Cache {
    /// A cache that keys nothing and stores nothing, which is `--no-cache`.
    pub fn disabled() -> Self {
        Cache {
            lock: None,
            rules: String::new(),
            found: BTreeMap::new(),
            used: BTreeMap::new(),
            report: Report::default(),
            prefixes: HashMap::new(),
            existing: None,
        }
    }

    /// The cache of a repository, against the taxonomy lock and the compiled
    /// rule set that key it.
    ///
    /// `rules` is [`rules_digest`] from the caller, not read here, on the same
    /// terms as `lock`: the caller is the one place that knows which binary
    /// this is, and a test that has to hold two rule sets in one process
    /// constructs two `Cache`s with two strings rather than two binaries.
    ///
    /// A file that is absent, unreadable, or written by another engine reads
    /// as an empty cache. None of the three is an error: the cost is one full
    /// run, and the alternative is a verb that refuses to check a corpus
    /// because of a file that holds no corpus content.
    pub fn at(root: &Path, lock: &str, rules: &str) -> Self {
        let found = std::fs::read_to_string(Self::path(root))
            .ok()
            .map(|text| read(&text))
            .unwrap_or_default();
        Cache {
            lock: Some(lock.to_string()),
            rules: rules.to_string(),
            found,
            used: BTreeMap::new(),
            report: Report::default(),
            prefixes: HashMap::new(),
            existing: None,
        }
    }

    /// Start recording the prior findings of `pass`'s rules, for the run that
    /// is about to walk its instances (#2103).
    pub(crate) fn begin_existing(&mut self, pass: crate::existing::Pass) {
        self.existing = Some(pass);
    }

    /// The pass that records the prior findings of `rule`, where the run
    /// records them.
    pub(crate) fn existing_for(&mut self, rule: &str) -> Option<&mut crate::existing::Pass> {
        self.existing.as_mut().filter(|pass| pass.wants(rule))
    }

    /// What the pass recorded, which ends it.
    pub(crate) fn take_existing(&mut self) -> crate::existing::Pass {
        self.existing.take().unwrap_or_default()
    }

    /// The cache of a repository, keyed by the taxonomy lock and by the rule
    /// set this binary compiles.
    ///
    /// This is [`Cache::at`] with [`rules_digest`] read here. A binary has one
    /// rule set for its whole life, so a caller that is a binary has nothing
    /// to pass, and a call site that passes nothing cannot pass a frozen
    /// value. [`Cache::at`] stays for the test that holds two rule sets in one
    /// process. See the module doc's seventh component.
    pub fn compiled(root: &Path, lock: &str) -> Self {
        Self::at(root, lock, &rules_digest())
    }

    pub fn path(root: &Path) -> PathBuf {
        root.join(CACHE)
    }

    pub fn report(&self) -> Report {
        self.report
    }

    /// Write what this run used, and hand back the path that refused.
    ///
    /// A cache that cannot be written is a run with no cache next time, which
    /// is slower and never wrong. So a failure here moves no verdict, and the
    /// caller says it in one line on standard error, the stream for facts
    /// about the disk. It never goes in the report, which is a fact about the
    /// corpus, and a cached run and `--no-cache` still write the same bytes
    /// to standard output. Before #1095 this said nothing at all, and a read
    /// only checkout then ran without a cache and never learned why.
    ///
    /// Every write leaves the directory carrying its own `.gitignore`, so a
    /// fresh corpus never shows the cache as untracked and never needs a line
    /// for it in a `.gitignore` of its own. The pattern excludes everything
    /// the directory holds except that one file, which is the file a
    /// reviewer would otherwise have to write by hand.
    ///
    /// # Errors
    ///
    /// The first path that could not be written, and the error of the host.
    /// Nothing after it is tried.
    pub fn write(&self, root: &Path) -> Result<(), (PathBuf, std::io::Error)> {
        let Some(_) = &self.lock else {
            return Ok(());
        };
        let path = Self::path(root);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| (parent.to_path_buf(), error))?;
            let ignore = parent.join(".gitignore");
            std::fs::write(&ignore, "*\n!.gitignore\n").map_err(|error| (ignore, error))?;
        }
        let mut text = String::from(FORMAT);
        text.push('\n');
        for (key, record) in &self.used {
            text.push_str(key);
            text.push('\t');
            text.push_str(record);
            text.push('\n');
        }
        std::fs::write(&path, text).map_err(|error| (path, error))
    }

    /// An instance the runner decided without asking a check.
    ///
    /// A skip is never stored, so there is nothing here to key and nothing to
    /// serve. It is accounted anyway, because `hits + misses + unkeyed` is the
    /// instance count of a run, and an instance in none of the three is one
    /// that a reader who checks the arithmetic cannot find. The callers
    /// are the skips that [`crate::scope`] writes itself. Two kinds are decided
    /// before a view exists: a row that carries no document, and a
    /// prior-reading rule in a run with no change. The third kind stands beside
    /// a verdict: what a rule says it cannot read
    /// ([`crate::scope::DocumentCheck::unread`]).
    pub(crate) fn undecided(&mut self) {
        self.report.unkeyed += 1;
    }

    /// The outcome of one instance, from this cache or from the check.
    ///
    /// The closure runs when the cache cannot answer, and it is the only place
    /// a check is called. So the cached path and the fresh path produce one
    /// value of one type. A difference between them is a difference this
    /// function made, and never one that two call sites drifted into.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn outcome<F>(
        &mut self,
        rule: &'static str,
        version: u32,
        scope: Scope,
        target: &str,
        reads: &[Input],
        clock: Option<Date>,
        prior: Option<Prior<'_>>,
        stated: Stated,
        resolution: Option<&str>,
        evaluate: F,
    ) -> Outcome
    where
        F: FnOnce() -> Outcome,
    {
        let Some(key) = self.key(
            rule, version, scope, target, reads, clock, prior, stated, resolution,
        ) else {
            self.report.unkeyed += 1;
            return evaluate();
        };

        if let Some(record) = self.found.get(&key).cloned() {
            if let Some(outcome) = decode(rule, &record) {
                self.report.hits += 1;
                self.used.insert(key, record);
                return outcome;
            }
        }

        let outcome = evaluate();
        match encode(&outcome) {
            Some(record) => {
                self.report.misses += 1;
                self.used.insert(key, record);
            }
            // A skip. It is not stored, and it is not a miss either: nothing
            // about it will ever come from a cache.
            None => self.report.unkeyed += 1,
        }
        outcome
    }

    /// The key of one instance, and nothing when one cannot be computed.
    ///
    /// The text below is what is hashed, and it is written out in full rather
    /// than folded into one string, so that a reader can see every component
    /// [the check layer](../../../../docs/spec/check-layer.md) names and check that none is missing.
    ///
    /// The lines down to `scope` name nothing about the instance, so they are
    /// hashed once for each rule, version and scope and the state is kept in
    /// `prefixes` (#1968). Every line is written straight into the digest
    /// with `writeln!`, so no line is built as a `String` of its own. The
    /// bytes hashed are the bytes this function hashed when it built the
    /// whole text first, and the test
    /// `a_memoized_prefix_gives_the_key_of_the_full_text_for_every_component`
    /// holds that over one warm cache.
    #[allow(clippy::too_many_arguments)]
    fn key(
        &mut self,
        rule: &'static str,
        version: u32,
        scope: Scope,
        target: &str,
        reads: &[Input],
        clock: Option<Date>,
        prior: Option<Prior<'_>>,
        stated: Stated,
        resolution: Option<&str>,
    ) -> Option<String> {
        let lock = self.lock.as_ref()?;
        let rules = &self.rules;
        let mut text = self
            .prefixes
            .entry((rule, version, scope))
            .or_insert_with(|| {
                let mut text = Hasher::new();
                let _ = writeln!(text, "headwater check key 1");
                let _ = writeln!(text, "lock {lock}");
                // The seventh component: see the module doc. `self.rules` is
                // [`rules_digest`] as the constructor received it, never
                // `crate::RULES` read here, so the two states this component
                // exists to tell apart are two strings rather than two
                // processes.
                let _ = writeln!(text, "rules {rules}");
                let _ = writeln!(text, "rule {rule}");
                let _ = writeln!(text, "version {version}");
                let _ = writeln!(
                    text,
                    "scope {} body={} phase_a={} clock={} prior={} claims={} observations={}",
                    scope.grain().name(),
                    scope.needs_body(),
                    scope.needs_phase_a(),
                    scope.needs_clock(),
                    scope.needs_prior(),
                    scope.needs_claims(),
                    scope.needs_observations()
                );
                // A line of its own rather than a member of the scope line,
                // and only where the scope declares it, so that adding it
                // moved the key of no rule that does not read a neighbour.
                // The neighbours themselves are in the read set below.
                if scope.needs_end_neighbours() {
                    let _ = writeln!(text, "end-neighbours true");
                }
                text
            })
            .clone();
        // The one injected value, and it is written exactly when the scope
        // admits it to the view. A scope that declares the clock and was handed
        // none cannot be keyed: the alternative is a key over an input that the
        // instance did read and that nothing in the key names.
        if scope.needs_clock() {
            let _ = writeln!(text, "clock {}", clock?.render());
        }
        // The second injected value, on the first one's terms. The check layer (docs/spec/check-layer.md): "the
        // content hash of that version joins the cache key like any other
        // input". The three states of the input write three different lines,
        // and a scope that declares the input and was handed nothing is not
        // keyed at all, which is the same refusal the clock takes one line up.
        //
        // The corpus grain declares the same input and is held against a set
        // rather than against one version, so there is no single `Prior` to
        // name here. A departed prior is in the read set below, and the
        // corpus runner writes the committed priors on the `resolution` line
        // (`scope::over_corpus` says why), so a component here would hash the
        // same bytes a second time. The grain is read rather than the argument,
        // because a `None` argument is also what an unkeyable document-scoped
        // instance looks like, and folding the two would leave that one keyed
        // on nothing.
        if scope.needs_prior() && scope.grain() != Grain::Corpus {
            let _ = writeln!(text, "prior {}", prior?.key());
        }
        // The edge grain's reading of the same input: the version of the
        // document that declared the entry. Unlike the line above, a run with
        // no change is keyed, because the instance ran and read that absence
        // (#1259). So the absence writes its own word.
        if scope.needs_declarer_prior() {
            let prior = prior.map_or_else(|| "none".to_string(), |prior| prior.key());
            let _ = writeln!(text, "declarer-prior {prior}");
            // Whether the change states that the declaring document was
            // re-verified. It is not a state of the prior version, so it has
            // a line of its own, and a run that states it is not served the
            // verdict of one that does not over the same prior (#1376).
            let _ = writeln!(text, "declarer-verified {}", stated.document);
            // Whether the change names the edge's target, and whether a
            // `verified` line names the edge. A re-verified document is
            // offered a stamp only on an edge one of them names, so a run that
            // names the target is not served the verdict of one that does not
            // over the same prior and the same statement (#1520).
            let _ = writeln!(
                text,
                "target-stated change={} verified={}",
                stated.target, stated.edge
            );
            // Whether the run asked for a baseline stamp. A run that asks is
            // offered a patch on an edge that recorded no digest, and a run
            // that does not is offered none, over the same tree. Without this
            // line a warm cache serves the second verdict to the first (#2016).
            let _ = writeln!(text, "baseline {}", stated.baseline);
        }
        // Escaped for the reason a record is: a target or a path is corpus
        // content, and a newline inside one would otherwise let a document
        // write a line of this text and claim another instance's key.
        let _ = writeln!(text, "target {}", Escaped(target));
        // What something outside the corpus told this run. See the module
        // comment: an anchor target is in no read set, because a read set is a
        // list of corpus paths and an anchor names something that is not one.
        // The line is absent for an instance that read no such thing, so a
        // scope that reaches no resolver keys exactly as it did.
        if let Some(resolution) = resolution {
            let _ = writeln!(text, "resolution {}", Escaped(resolution));
        }
        for input in reads {
            // An input the walk never read. The result cannot be keyed on a
            // hash that does not exist, and inventing one is the correctness
            // bug the check layer (docs/spec/check-layer.md) names. So this instance is evaluated on every run.
            let digest = input.digest.as_ref()?;
            let _ = writeln!(text, "input {} {digest}", Escaped(&input.path));
        }
        Some(text.finish_hex())
    }

    /// The key of an instance that read nothing outside the corpus, which is
    /// every scope but the edge.
    ///
    /// A shorthand for the tests below, so that the one component a resolver
    /// decides is written out only where it is the subject of the test.
    #[cfg(test)]
    fn plain_key(
        &mut self,
        rule: &'static str,
        version: u32,
        scope: Scope,
        target: &str,
        reads: &[Input],
        clock: Option<Date>,
    ) -> Option<String> {
        self.key(
            rule,
            version,
            scope,
            target,
            reads,
            clock,
            None,
            Stated::NONE,
            None,
        )
    }
}

/// One outcome as a record, and nothing for an outcome a cache does not hold.
///
/// The rule is not written. The key already fixes it, and a record that
/// carried it could disagree with the key that found it.
///
/// The obligation is not written for a stronger reason. `crate::run` stamps it
/// from the control that names the rule, so a record that carried one would be
/// a second place the binding lives. That is the drift [`crate::register`]
/// exists to prevent.
///
/// A verdict may hold several findings, so the record states how many, then
/// writes six fields for each, then the patch. The count lets a reader tell a
/// truncated record from a complete one. The alternative is a second separator
/// character that every field would then have to escape.
///
/// The patch opens with a word that says its shape, and each shape has a fixed
/// number of fields after that word. So the reader knows how far the finding
/// runs without a second count, and a shape this reader does not know is a
/// record it drops rather than a record it half-reads.
fn encode(outcome: &Outcome) -> Option<String> {
    cached_form(outcome)
}

/// The record a cache stores for one outcome, and nothing for an outcome it
/// does not hold. [`encode`] is this function, under the name the cache calls.
///
/// It is public for one reader: `tests/editions.rs` digests every verdict a
/// rule reaches over the recorded corpora, and it must digest exactly what a
/// cache would serve back. A second statement of this format in that test
/// could drift from this one, and then the ledger and the cache would disagree
/// about what a verdict is. It is hidden because no other caller needs it.
#[doc(hidden)]
pub fn cached_form(outcome: &Outcome) -> Option<String> {
    match outcome {
        Outcome::Passed => Some("passed".to_string()),
        Outcome::Skipped(_) => None,
        Outcome::Failed(findings) => {
            let mut record = format!("failed\t{}", findings.len());
            for finding in findings {
                record.push_str(&format!(
                    "\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    finding.severity,
                    finding.line,
                    finding.column,
                    escape(&finding.path),
                    escape(&finding.message),
                    escape(&finding.remediation),
                    encode_patch(finding.patch.as_ref()),
                ));
            }
            Some(record)
        }
    }
}

/// A patch as the fields of a record, opening with the word that says its
/// shape.
fn encode_patch(patch: Option<&Patch>) -> String {
    match patch {
        None => "none".to_string(),
        Some(Patch::Text {
            path,
            start,
            end,
            expect,
            replacement,
        }) => format!(
            "text\t{start}\t{end}\t{}\t{}\t{}",
            escape(path),
            escape(expect),
            escape(replacement)
        ),
        // A half over a list target is its own shape word too, for the reason
        // `attributed` gives, so a record of a scalar half reads as it did
        // before #2016, and an engine before it drops a `listed` record as a
        // shape it does not know. Each count comes before what it counts.
        Some(Patch::Half {
            path,
            relation,
            id,
            members: Some(members),
            attributes,
        }) => {
            let mut record = format!(
                "listed\t{}\t{}\t{}\t{}",
                escape(path),
                escape(relation),
                escape(id),
                members.len()
            );
            for member in members {
                record.push_str(&format!("\t{}", escape(member)));
            }
            record.push_str(&format!("\t{}", attributes.len()));
            for (name, value) in attributes {
                record.push_str(&format!("\t{}\t{}", escape(name), escape(value)));
            }
            record
        }
        Some(Patch::Half {
            path,
            relation,
            id,
            members: None,
            attributes,
        }) if attributes.is_empty() => format!(
            "half\t{}\t{}\t{}",
            escape(path),
            escape(relation),
            escape(id)
        ),
        // A half with attributes is its own shape word, so a record an earlier
        // engine wrote as `half` reads exactly as it did. The count comes
        // first because one record holds several findings in a row and a
        // reader has to know where this patch ends.
        Some(Patch::Half {
            path,
            relation,
            id,
            members: None,
            attributes,
        }) => {
            let mut record = format!(
                "attributed\t{}\t{}\t{}\t{}",
                escape(path),
                escape(relation),
                escape(id),
                attributes.len()
            );
            for (name, value) in attributes {
                record.push_str(&format!("\t{}\t{}", escape(name), escape(value)));
            }
            record
        }
        Some(Patch::Create { path, contents }) => {
            format!("create\t{}\t{}", escape(path), escape(contents))
        }
        // The count first, for the reason `attributed` gives.
        Some(Patch::Facets { path, set }) => {
            let mut record = format!("facets\t{}\t{}", escape(path), set.len());
            for (facet, expect, value) in set {
                record.push_str(&format!(
                    "\t{}\t{}\t{}",
                    escape(facet),
                    escape(expect),
                    escape(value)
                ));
            }
            record
        }
        // The count first, for the reason `attributed` gives.
        Some(Patch::Relocate { path, key, ids }) => {
            let mut record = format!("relocate\t{}\t{}\t{}", escape(path), escape(key), ids.len());
            for id in ids {
                record.push_str(&format!("\t{}", escape(id)));
            }
            record
        }
        Some(Patch::Remove { path, key, expect }) => format!(
            "remove\t{}\t{}\t{}",
            escape(path),
            escape(key),
            escape(expect)
        ),
        Some(Patch::Repoint { path, from, to }) => format!(
            "repoint\t{}\t{}\t{}",
            escape(path),
            escape(from),
            escape(to)
        ),
        // The count first, for the reason `attributed` gives.
        Some(Patch::Destination {
            path,
            start,
            end,
            from,
            to,
            claims,
        }) => {
            let mut record = format!(
                "destination\t{start}\t{end}\t{}\t{}\t{}\t{}",
                escape(path),
                escape(from),
                escape(to),
                claims.len()
            );
            for claim in claims {
                record.push_str(&format!("\t{}", escape(claim)));
            }
            record
        }
    }
}

/// The patch a record carries, and nothing for a shape this reader does not
/// know.
///
/// The outer `Option` is the read: `None` means the record is unreadable and
/// the entry is dropped. The inner one is the finding's own, and `none` is the
/// ordinary case for a rule that offers no patch.
fn decode_patch<'a>(fields: &mut impl Iterator<Item = &'a str>) -> Option<Option<Patch>> {
    match fields.next()? {
        "none" => Some(None),
        "text" => Some(Some(Patch::Text {
            start: fields.next()?.parse().ok()?,
            end: fields.next()?.parse().ok()?,
            path: unescape(fields.next()?),
            expect: unescape(fields.next()?),
            replacement: unescape(fields.next()?),
        })),
        "half" => Some(Some(Patch::Half {
            path: unescape(fields.next()?),
            relation: unescape(fields.next()?),
            id: unescape(fields.next()?),
            members: None,
            attributes: Vec::new(),
        })),
        "attributed" => {
            let path = unescape(fields.next()?);
            let relation = unescape(fields.next()?);
            let id = unescape(fields.next()?);
            let count: usize = fields.next()?.parse().ok()?;
            let mut attributes = Vec::with_capacity(count);
            for _ in 0..count {
                attributes.push((unescape(fields.next()?), unescape(fields.next()?)));
            }
            Some(Some(Patch::Half {
                path,
                relation,
                id,
                members: None,
                attributes,
            }))
        }
        "listed" => {
            let path = unescape(fields.next()?);
            let relation = unescape(fields.next()?);
            let id = unescape(fields.next()?);
            let count: usize = fields.next()?.parse().ok()?;
            let mut members = Vec::with_capacity(count);
            for _ in 0..count {
                members.push(unescape(fields.next()?));
            }
            let count: usize = fields.next()?.parse().ok()?;
            let mut attributes = Vec::with_capacity(count);
            for _ in 0..count {
                attributes.push((unescape(fields.next()?), unescape(fields.next()?)));
            }
            Some(Some(Patch::Half {
                path,
                relation,
                id,
                members: Some(members),
                attributes,
            }))
        }
        "create" => Some(Some(Patch::Create {
            path: unescape(fields.next()?),
            contents: unescape(fields.next()?),
        })),
        "facets" => {
            let path = unescape(fields.next()?);
            let count: usize = fields.next()?.parse().ok()?;
            let mut set = Vec::with_capacity(count);
            for _ in 0..count {
                set.push((
                    unescape(fields.next()?),
                    unescape(fields.next()?),
                    unescape(fields.next()?),
                ));
            }
            Some(Some(Patch::Facets { path, set }))
        }
        "relocate" => {
            let path = unescape(fields.next()?);
            let key = unescape(fields.next()?);
            let count: usize = fields.next()?.parse().ok()?;
            let mut ids = Vec::with_capacity(count);
            for _ in 0..count {
                ids.push(unescape(fields.next()?));
            }
            Some(Some(Patch::Relocate { path, key, ids }))
        }
        "remove" => Some(Some(Patch::Remove {
            path: unescape(fields.next()?),
            key: unescape(fields.next()?),
            expect: unescape(fields.next()?),
        })),
        "repoint" => Some(Some(Patch::Repoint {
            path: unescape(fields.next()?),
            from: unescape(fields.next()?),
            to: unescape(fields.next()?),
        })),
        "destination" => {
            let start = fields.next()?.parse().ok()?;
            let end = fields.next()?.parse().ok()?;
            let path = unescape(fields.next()?);
            let from = unescape(fields.next()?);
            let to = unescape(fields.next()?);
            let count: usize = fields.next()?.parse().ok()?;
            let mut claims = Vec::with_capacity(count);
            for _ in 0..count {
                claims.push(unescape(fields.next()?));
            }
            Some(Some(Patch::Destination {
                path,
                start,
                end,
                from,
                to,
                claims,
            }))
        }
        _ => None,
    }
}

/// One record as an outcome, and nothing for a record this engine cannot read.
fn decode(rule: &'static str, record: &str) -> Option<Outcome> {
    let mut fields = record.split('\t');
    match fields.next()? {
        "passed" => match fields.next() {
            None => Some(Outcome::Passed),
            Some(_) => None,
        },
        "failed" => {
            let count: usize = fields.next()?.parse().ok()?;
            // A verdict with no findings is a pass, and this format never
            // writes one. A record that claims zero came from somewhere else.
            if count == 0 {
                return None;
            }
            let mut findings = Vec::with_capacity(count);
            for _ in 0..count {
                let severity = match fields.next()? {
                    "error" => Severity::Error,
                    "warn" => Severity::Warn,
                    "info" => Severity::Info,
                    _ => return None,
                };
                findings.push(Finding {
                    rule,
                    severity,
                    obligation: None,
                    line: fields.next()?.parse().ok()?,
                    column: fields.next()?.parse().ok()?,
                    path: unescape(fields.next()?),
                    message: unescape(fields.next()?),
                    remediation: unescape(fields.next()?),
                    patch: decode_patch(&mut fields)?,
                });
            }
            match fields.next() {
                None => Some(Outcome::Failed(findings)),
                Some(_) => None,
            }
        }
        _ => None,
    }
}

/// The file as entries. A line this reader cannot make sense of is dropped,
/// which costs one evaluation and can never change a verdict.
fn read(text: &str) -> BTreeMap<String, String> {
    let mut lines = text.lines();
    if lines.next() != Some(FORMAT) {
        return BTreeMap::new();
    }
    lines
        .filter_map(|line| {
            let (key, record) = line.split_once('\t')?;
            Some((key.to_string(), record.to_string()))
        })
        .collect()
}

/// A field, with the two characters the record format spends made writable.
fn escape(text: &str) -> String {
    Escaped(text).to_string()
}

/// A field as [`escape`] writes it, without building the escaped `String`:
/// the form a key line writes straight into its digest. A backslash, a tab
/// and a newline are each written as a backslash and a letter, and every
/// other byte as itself, which is what three `replace` calls in that order
/// wrote: the backslash goes first, so no escape is escaped twice.
struct Escaped<'a>(&'a str);

impl std::fmt::Display for Escaped<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = self.0;
        let mut from = 0;
        for (at, byte) in text.bytes().enumerate() {
            let written = match byte {
                b'\\' => "\\\\",
                b'\t' => "\\t",
                b'\n' => "\\n",
                _ => continue,
            };
            out.write_str(&text[from..at])?;
            out.write_str(written)?;
            from = at + 1;
        }
        out.write_str(&text[from..])
    }
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match characters.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            // A sequence this writer never produces. Kept as written, because
            // a reader that guessed would return a message that differs from
            // the one the check would produce.
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {

    /// A half with attributes survives a round trip through a record, and a
    /// half with none is written in the shape an earlier engine wrote, so a
    /// record already on disk reads exactly as it did (#952).
    #[test]
    fn a_half_with_attributes_round_trips_and_a_bare_half_keeps_its_shape() {
        let attributed = Patch::Half {
            path: "docs/a.md".to_string(),
            relation: "governs".to_string(),
            id: ".githooks/pre-commit".to_string(),
            members: None,
            attributes: vec![
                ("cue".to_string(), "the gate".to_string()),
                ("verified_revision".to_string(), "sha256:ab".to_string()),
            ],
        };
        let bare = Patch::Half {
            path: "docs/a.md".to_string(),
            relation: "cited_by".to_string(),
            id: "D-1".to_string(),
            members: None,
            attributes: Vec::new(),
        };
        let record = format!(
            "{}\t{}",
            encode_patch(Some(&attributed)),
            encode_patch(Some(&bare))
        );
        assert!(encode_patch(Some(&bare)).starts_with("half\t"));
        let mut fields = record.split('\t');
        assert_eq!(decode_patch(&mut fields), Some(Some(attributed)));
        assert_eq!(decode_patch(&mut fields), Some(Some(bare)));
        assert_eq!(fields.next(), None);
    }

    /// A half over a list target keeps its members, in their order and with
    /// a comma inside one, through a record, so a warm cache replays the
    /// patch a cold run offers. A record of a scalar half written before
    /// #2016 still reads, as a half with no members, and a record that
    /// follows a list half in one row still starts where it should (#2016).
    #[test]
    fn a_list_half_round_trips_and_an_old_record_still_reads() {
        let listed = Patch::Half {
            path: "docs/a.md".to_string(),
            relation: "governs".to_string(),
            id: "b.sh, x, y.sh".to_string(),
            members: Some(vec!["b.sh".to_string(), "x, y.sh".to_string()]),
            attributes: vec![("verified_revision".to_string(), "sha256:ab".to_string())],
        };
        let encoded = encode_patch(Some(&listed));
        assert!(encoded.starts_with("listed\t"), "{encoded}");
        let old = "attributed\tdocs/a.md\tgoverns\ta.sh\t1\tverified_revision\tsha256:cd";
        let record = format!("{encoded}\t{old}");
        let mut fields = record.split('\t');
        assert_eq!(decode_patch(&mut fields), Some(Some(listed)));
        assert_eq!(
            decode_patch(&mut fields),
            Some(Some(Patch::Half {
                path: "docs/a.md".to_string(),
                relation: "governs".to_string(),
                id: "a.sh".to_string(),
                members: None,
                attributes: vec![("verified_revision".to_string(), "sha256:cd".to_string())],
            }))
        );
        assert_eq!(fields.next(), None);
    }

    /// A facet patch survives a round trip, with every write in its order, so
    /// a cached finding keeps the fix it was reported with (#1198).
    #[test]
    fn a_facet_patch_round_trips() {
        let facets = Patch::Facets {
            path: "docs/a.md".to_string(),
            set: vec![
                (
                    "status".to_string(),
                    "current".to_string(),
                    "superseded".to_string(),
                ),
                (
                    "status_since".to_string(),
                    "2026-07-01".to_string(),
                    "2026-08-05".to_string(),
                ),
            ],
        };
        let record = format!("{}\tnone", encode_patch(Some(&facets)));
        let mut fields = record.split('\t');
        assert_eq!(decode_patch(&mut fields), Some(Some(facets)));
        assert_eq!(decode_patch(&mut fields), Some(None));
        assert_eq!(fields.next(), None);
    }

    /// A removal survives a round trip with its key and the value the check
    /// read, and a patch after it still reads, so a cached restatement keeps
    /// its patch (#2383).
    #[test]
    fn a_remove_patch_round_trips() {
        let remove = Patch::Remove {
            path: "docs/a b.md".to_string(),
            key: "context".to_string(),
            expect: "bill\ting".to_string(),
        };
        let record = format!("{}\tnone", encode_patch(Some(&remove)));
        let mut fields = record.split('\t');
        assert_eq!(decode_patch(&mut fields), Some(Some(remove)));
        assert_eq!(decode_patch(&mut fields), Some(None));
        assert_eq!(fields.next(), None);
    }

    /// A re-pointed claim and a rewritten destination each survive a round
    /// trip, and a patch after each still reads, so a cached finding of a
    /// folder move keeps its patch (#2383).
    #[test]
    fn a_repoint_and_a_destination_round_trip() {
        let repoint = Patch::Repoint {
            path: ".headwater/ids/decision_id/DR-1".to_string(),
            from: "docs/a b.md".to_string(),
            to: "docs/old/a b.md".to_string(),
        };
        let destination = Patch::Destination {
            path: "docs/c.md".to_string(),
            start: 12,
            end: 40,
            from: "a%20b.md#x".to_string(),
            to: "old/a%20b.md#x".to_string(),
            claims: vec![
                ".headwater/ids/decision_id/DR-1".to_string(),
                ".headwater/ids/decision_id/DR-\t2".to_string(),
            ],
        };
        for patch in [repoint, destination] {
            let record = format!("{}\tnone", encode_patch(Some(&patch)));
            let mut fields = record.split('\t');
            assert_eq!(decode_patch(&mut fields), Some(Some(patch)));
            assert_eq!(decode_patch(&mut fields), Some(None));
            assert_eq!(fields.next(), None);
        }
    }

    /// A relocation survives a round trip with its identifiers in order, and a
    /// patch after it still reads, so a cached finding keeps its move (#1639).
    #[test]
    fn a_relocate_patch_round_trips() {
        let relocate = Patch::Relocate {
            path: "docs/a.md".to_string(),
            key: "conflicts_with".to_string(),
            ids: vec!["D-2".to_string(), "D-1".to_string()],
        };
        let record = format!("{}\tnone", encode_patch(Some(&relocate)));
        let mut fields = record.split('\t');
        assert_eq!(decode_patch(&mut fields), Some(Some(relocate)));
        assert_eq!(decode_patch(&mut fields), Some(None));
        assert_eq!(fields.next(), None);
    }
    use super::*;
    use crate::context::Date;
    use crate::scope::Scope;
    use headwater_yaml::Mapping;

    /// [`digest_of`] moves on membership and stands still on order, and two
    /// sets that differ by one rule never collide.
    #[test]
    fn the_rules_digest_is_membership_not_order() {
        let a = digest_of(&["a", "b", "c"]);
        let reordered = digest_of(&["c", "a", "b"]);
        let added = digest_of(&["a", "b", "c", "d"]);
        let removed = digest_of(&["a", "b"]);
        assert_eq!(a, reordered, "reordering the same rules moved the digest");
        assert_ne!(a, added, "adding a rule left the digest where it was");
        assert_ne!(a, removed, "removing a rule left the digest where it was");
        assert_ne!(added, removed, "two different sets collided");
    }

    fn finding() -> Finding {
        Finding {
            rule: "test.rule",
            severity: Severity::Warn,
            obligation: None,
            path: "docs/spec/check-layer.md".to_string(),
            line: 12,
            column: 3,
            message: "a message with a\ttab and a\nnewline and a \\ in it".to_string(),
            remediation: "do the thing".to_string(),
            patch: Some(Patch::Text {
                path: "docs/spec/check-layer.md".to_string(),
                start: 41,
                end: 50,
                expect: "behaviour".to_string(),
                replacement: "behavior".to_string(),
            }),
        }
    }

    /// Every field of a finding survives the file, and the two the runner owns
    /// come back the way the runner sets them.
    #[test]
    fn a_failed_outcome_round_trips_through_a_record() {
        let record = encode(&Outcome::Failed(vec![finding()])).expect("a verdict is stored");
        assert!(!record.contains('\n'), "a record is one line: {record}");
        let Some(Outcome::Failed(back)) = decode("test.rule", &record) else {
            panic!("the record did not read back");
        };
        assert_eq!(back, vec![finding()]);
    }

    /// A verdict with several findings comes back whole and in order.
    ///
    /// A record that held one of them would make a warm run report less than a
    /// cold one, which is the cache changing a verdict.
    #[test]
    fn every_finding_of_one_verdict_survives_the_record() {
        let mut second = finding();
        second.line = 40;
        second.message = "another\tone".to_string();
        let outcome = Outcome::Failed(vec![finding(), second.clone()]);
        let record = encode(&outcome).expect("a verdict is stored");
        let Some(Outcome::Failed(back)) = decode("test.rule", &record) else {
            panic!("the record did not read back");
        };
        assert_eq!(back, vec![finding(), second]);
    }

    #[test]
    fn a_passed_outcome_round_trips_and_a_skip_is_never_stored() {
        assert!(matches!(
            decode("r", &encode(&Outcome::Passed).expect("stored")),
            Some(Outcome::Passed)
        ));
        assert_eq!(encode(&Outcome::Skipped("a reason".to_string())), None);
    }

    /// A record from a later engine, a truncated one, and a corrupted one are
    /// each a miss rather than a wrong answer.
    #[test]
    fn a_record_this_engine_cannot_read_is_a_miss() {
        for record in [
            "failed\t1\tcritical\t1\t1\tp\tm\tr\tnone",
            "failed\t1\terror\tnot-a-line\t1\tp\tm\tr\tnone",
            "failed\t1\terror\t1\t1\tp\tm\tr",
            "failed\t1\terror\t1\t1\tp\tm\tr\tnone\tone-more",
            "failed\t2\terror\t1\t1\tp\tm\tr\tnone",
            "failed\t0",
            "failed\tmany\terror\t1\t1\tp\tm\tr\tnone",
            "failed\terror\t1\t1\tp\tm\tr\tnone",
            // A patch shape this engine does not know, and one whose fields
            // run out. Neither is half-read: the record is dropped.
            "failed\t1\terror\t1\t1\tp\tm\tr\tsomething-else\tx",
            "failed\t1\terror\t1\t1\tp\tm\tr\ttext\t3",
            "failed\t1\terror\t1\t1\tp\tm\tr\ttext\tnot-an-offset\t4\tp\ta\tb",
            "failed\t1\terror\t1\t1\tp\tm\tr\thalf\tp\trel",
            "passed\tand-something-else",
            "reused",
            "",
        ] {
            assert!(decode("r", record).is_none(), "{record} read as an outcome");
        }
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

    /// The directory `write` creates carries its own `.gitignore`, so a fresh
    /// corpus never needs one written by hand for the cache to stay out of
    /// the repository. The pattern excludes the cache file and keeps the
    /// ignore file itself, which is the one a reviewer would otherwise write.
    #[test]
    fn write_leaves_a_gitignore_that_excludes_the_cache_and_keeps_itself() {
        let root = Scratch(std::env::temp_dir().join(format!(
            "headwater-write-leaves-a-gitignore-{}",
            std::process::id()
        )));
        let _ = std::fs::remove_dir_all(&root);
        Cache::at(&root, "sha256:lock", "sha256:rules")
            .write(&root)
            .expect("the cache writes");
        let ignore = std::fs::read_to_string(root.join(".headwater/cache/.gitignore"))
            .expect("write created the ignore file");
        assert_eq!(ignore, "*\n!.gitignore\n");
        assert!(Cache::path(&root).is_file(), "no cache file was written");
    }

    /// A file from another engine is an empty cache and never a refusal.
    #[test]
    fn a_file_this_engine_did_not_write_reads_as_an_empty_cache() {
        assert!(read("headwater check cache 3\nk\tpassed\n").is_empty());
        assert!(read("").is_empty());
        assert_eq!(
            read(&format!("{FORMAT}\nk\tpassed\nno-tab-here\n")).len(),
            1
        );
    }

    fn inputs(digest: Option<&str>) -> Vec<Input> {
        vec![Input::new("a.md", digest)]
    }

    fn cache() -> Cache {
        Cache::at(Path::new("/nonexistent"), "sha256:lock", "sha256:rules")
    }

    fn day(text: &str) -> Option<Date> {
        Some(Date::parse(text).expect("a date"))
    }

    /// Each component of the key changes it, which is the property that makes
    /// the cache incapable of changing a verdict.
    #[test]
    fn every_component_of_the_key_moves_it() {
        let scope = Scope::document(false, false, false, false);
        let base = cache()
            .plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:one")), None)
            .expect("a key");

        let others = [
            cache().plain_key("other", 1, scope, "a.md", &inputs(Some("sha256:one")), None),
            cache().plain_key("r", 2, scope, "a.md", &inputs(Some("sha256:one")), None),
            cache().plain_key(
                "r",
                1,
                Scope::document(true, false, false, false),
                "a.md",
                &inputs(Some("sha256:one")),
                None,
            ),
            cache().plain_key(
                "r",
                1,
                Scope::document(false, true, false, false),
                "a.md",
                &inputs(Some("sha256:one")),
                None,
            ),
            cache().plain_key(
                "r",
                1,
                Scope::edge(false, false, false, false),
                "a.md",
                &inputs(Some("sha256:one")),
                None,
            ),
            cache().plain_key(
                "r",
                1,
                Scope::neighbourhood(false),
                "a.md",
                &inputs(Some("sha256:one")),
                None,
            ),
            cache().plain_key("r", 1, scope, "b.md", &inputs(Some("sha256:one")), None),
            cache().plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:two")), None),
            cache().plain_key(
                "r",
                1,
                scope,
                "a.md",
                &[Input::new("b.md", Some("sha256:one"))],
                None,
            ),
            cache().plain_key(
                "r",
                1,
                Scope::document(false, false, true, false),
                "a.md",
                &inputs(Some("sha256:one")),
                day("2026-08-12"),
            ),
            Cache::at(Path::new("/nonexistent"), "sha256:other", "sha256:rules").plain_key(
                "r",
                1,
                scope,
                "a.md",
                &inputs(Some("sha256:one")),
                None,
            ),
            Cache::at(
                Path::new("/nonexistent"),
                "sha256:lock",
                "sha256:other-rules",
            )
            .plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:one")), None),
        ];
        for (index, other) in others.iter().enumerate() {
            assert_ne!(
                Some(&base),
                other.as_ref(),
                "component {index} is not keyed"
            );
        }
    }

    /// The end-neighbour flag moves the key of an edge scope that declares
    /// it, and it moves no key of a scope that does not: the two edge scopes
    /// below differ in that flag alone (#1541).
    #[test]
    fn the_end_neighbour_flag_moves_the_key() {
        let key = |scope| {
            cache()
                .plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:one")), None)
                .expect("a key")
        };
        assert_ne!(
            key(Scope::edge(false, false, false, false)),
            key(Scope::edge(false, false, false, true))
        );
    }

    /// A field escaped as `escape` wrote it before it became one pass over
    /// the bytes (#1968): three `replace` calls, the backslash first. The
    /// reference below uses this, so a defect in [`Escaped`] cannot hide by
    /// being on both sides of a comparison.
    fn reference_escape(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('\t', "\\t")
            .replace('\n', "\\n")
    }

    /// One pass over the bytes escapes as the three `replace` calls did,
    /// for the record and for the key alike.
    #[test]
    fn a_field_escapes_as_three_replacements_did() {
        for text in [
            "",
            "plain",
            "\\",
            "\t",
            "\n",
            "\\t",
            "a\\b\tc\nd",
            "\\\\\n\n\t\t",
            "ends with \\",
            "naïve \u{2028} line\n",
        ] {
            assert_eq!(escape(text), reference_escape(text), "{text:?}");
            assert_eq!(unescape(&escape(text)), text, "{text:?}");
        }
    }

    /// The text a key is the digest of, written out in full for every
    /// instance, as [`Cache::key`] wrote it before it hashed the first lines
    /// once for each rule (#1968). It is the reference the memoized key is
    /// held against, so it never shares code with the key it checks.
    #[allow(clippy::too_many_arguments)]
    fn reference_text(
        lock: &str,
        rules: &str,
        rule: &str,
        version: u32,
        scope: Scope,
        target: &str,
        reads: &[Input],
        clock: Option<Date>,
        prior: Option<Prior<'_>>,
        stated: Stated,
        resolution: Option<&str>,
    ) -> Option<String> {
        let mut text = String::from("headwater check key 1\n");
        text.push_str(&format!("lock {lock}\n"));
        text.push_str(&format!("rules {rules}\n"));
        text.push_str(&format!("rule {rule}\n"));
        text.push_str(&format!("version {version}\n"));
        text.push_str(&format!(
            "scope {} body={} phase_a={} clock={} prior={} claims={} observations={}\n",
            scope.grain().name(),
            scope.needs_body(),
            scope.needs_phase_a(),
            scope.needs_clock(),
            scope.needs_prior(),
            scope.needs_claims(),
            scope.needs_observations()
        ));
        if scope.needs_end_neighbours() {
            text.push_str("end-neighbours true\n");
        }
        if scope.needs_clock() {
            text.push_str(&format!("clock {}\n", clock?.render()));
        }
        if scope.needs_prior() && scope.grain() != Grain::Corpus {
            text.push_str(&format!("prior {}\n", prior?.key()));
        }
        if scope.needs_declarer_prior() {
            let prior = prior.map_or_else(|| "none".to_string(), |prior| prior.key());
            text.push_str(&format!("declarer-prior {prior}\n"));
            text.push_str(&format!("declarer-verified {}\n", stated.document));
            text.push_str(&format!(
                "target-stated change={} verified={}\n",
                stated.target, stated.edge
            ));
            text.push_str(&format!("baseline {}\n", stated.baseline));
        }
        text.push_str(&format!("target {}\n", reference_escape(target)));
        if let Some(resolution) = resolution {
            text.push_str(&format!("resolution {}\n", reference_escape(resolution)));
        }
        for input in reads {
            let digest = input.digest.as_ref()?;
            text.push_str(&format!(
                "input {} {digest}\n",
                reference_escape(&input.path)
            ));
        }
        Some(text)
    }

    /// One row of the grid below: every argument [`Cache::key`] takes.
    struct Row<'a> {
        rule: &'static str,
        version: u32,
        scope: Scope,
        target: &'a str,
        reads: Vec<Input>,
        clock: Option<Date>,
        prior: Option<Prior<'a>>,
        stated: Stated,
        resolution: Option<&'a str>,
    }

    /// The key of every instance is the digest of its full text, when one
    /// cache keys them all in one run.
    ///
    /// [`Cache::key`] hashes the lines that name the rule, its version and its
    /// scope once and keeps the state for every later instance with the same
    /// three (#1968). A memo keyed on less than all three would hand one
    /// instance the first lines of another, which is the key that omits an
    /// input [the check layer](../../../../docs/spec/check-layer.md) calls a correctness bug. The case above builds a fresh
    /// cache for every key, so it can never see a memo. This one uses one
    /// cache for the whole grid, so every row after the first meets a warm
    /// memo, and it holds each key against [`reference_text`] rather than
    /// against another key.
    #[test]
    fn a_memoized_prefix_gives_the_key_of_the_full_text_for_every_component() {
        let document = Scope::document(false, false, false, false);
        let edge = Scope::edge(false, false, true, false);
        let facets = Mapping::default();
        let body = headwater_doc::BodyDigest::known("sha256:body");
        let one = |path: &str, digest: &str| Input::new(path, Some(digest));
        let row = |rule, version, scope| Row {
            rule,
            version,
            scope,
            target: "a.md",
            reads: vec![one("a.md", "sha256:one")],
            clock: None,
            prior: None,
            stated: Stated::NONE,
            resolution: None,
        };
        let rows = vec![
            row("r", 1, document),
            row("other", 1, document),
            row("r", 2, document),
            row("r", 1, Scope::document(true, false, false, false)),
            row("r", 1, Scope::document(false, true, false, false)),
            row("r", 1, Scope::neighbourhood(false)),
            Row {
                clock: day("2026-08-12"),
                ..row("r", 1, Scope::document(false, false, true, false))
            },
            Row {
                clock: day("2026-08-13"),
                ..row("r", 1, Scope::document(false, false, true, false))
            },
            Row {
                prior: Some(Prior::Added),
                ..row("r", 1, Scope::document(false, false, false, true))
            },
            Row {
                prior: Some(Prior::Committed {
                    digest: "sha256:before",
                    facets: &facets,
                    body_digest: &body,
                }),
                ..row("r", 1, Scope::document(false, false, false, true))
            },
            row("e", 1, edge),
            Row {
                prior: Some(Prior::Unchanged),
                ..row("e", 1, edge)
            },
            Row {
                stated: Stated {
                    document: true,
                    ..Stated::NONE
                },
                ..row("e", 1, edge)
            },
            Row {
                stated: Stated {
                    target: true,
                    ..Stated::NONE
                },
                ..row("e", 1, edge)
            },
            Row {
                stated: Stated {
                    edge: true,
                    ..Stated::NONE
                },
                ..row("e", 1, edge)
            },
            Row {
                stated: Stated {
                    baseline: true,
                    ..Stated::NONE
                },
                ..row("e", 1, edge)
            },
            Row {
                resolution: Some("anchor #x resolved"),
                ..row("e", 1, edge)
            },
            Row {
                reads: vec![],
                ..row("r", 1, document)
            },
            Row {
                reads: vec![one("a.md", "sha256:one"), one("b.md", "sha256:two")],
                ..row("r", 1, document)
            },
            Row {
                target: "a.md\ninput b.md sha256:forged\\",
                ..row("r", 1, document)
            },
        ];

        let mut cache = cache();
        let mut keys = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let key = |cache: &mut Cache| {
                cache.key(
                    row.rule,
                    row.version,
                    row.scope,
                    row.target,
                    &row.reads,
                    row.clock,
                    row.prior,
                    row.stated,
                    row.resolution,
                )
            };
            let expected = reference_text(
                "sha256:lock",
                "sha256:rules",
                row.rule,
                row.version,
                row.scope,
                row.target,
                &row.reads,
                row.clock,
                row.prior,
                row.stated,
                row.resolution,
            )
            .map(|text| headwater_hash::hex(text.as_bytes()));
            assert!(expected.is_some(), "row {index} has no reference key");
            let first = key(&mut cache);
            assert_eq!(first, expected, "row {index} is not the key of its text");
            // The memo is not used up by the call that read it.
            assert_eq!(key(&mut cache), first, "row {index} keyed twice moved");
            keys.push(first);
        }
        for (index, key) in keys.iter().enumerate() {
            for (other, later) in keys.iter().enumerate().skip(index + 1) {
                assert_ne!(key, later, "rows {index} and {other} share a key");
            }
        }
        // Each row again, in reverse, against a memo that every rule, version
        // and scope of the grid has written.
        for (index, row) in rows.iter().enumerate().rev() {
            let again = cache.key(
                row.rule,
                row.version,
                row.scope,
                row.target,
                &row.reads,
                row.clock,
                row.prior,
                row.stated,
                row.resolution,
            );
            assert_eq!(again, keys[index], "row {index} moved on a warm memo");
        }
        // An unkeyable instance after a keyed one on the same prefix is still
        // unkeyable, and leaves the memo good for the next.
        let unkeyable = cache.key(
            "r",
            1,
            Scope::document(false, false, true, false),
            "a.md",
            &inputs(Some("sha256:one")),
            None,
            None,
            Stated::NONE,
            None,
        );
        assert_eq!(unkeyable, None);
        let missing_digest = cache.key(
            "r",
            1,
            document,
            "a.md",
            &inputs(None),
            None,
            None,
            Stated::NONE,
            None,
        );
        assert_eq!(missing_digest, None);
        assert_eq!(
            cache.plain_key("r", 1, document, "a.md", &inputs(Some("sha256:one")), None),
            keys[0]
        );
    }

    /// The constructor a binary calls keys on the rule set it compiles.
    ///
    /// `Cache::compiled` is `Cache::at` with `rules_digest()` read inside it,
    /// so the two give one key. A constructor that read some other digest, or
    /// none, would give a key that does not move when a rule enters or leaves
    /// the set, which is the failure the seventh component closes.
    #[test]
    fn the_compiled_constructor_keys_on_the_compiled_rule_set() {
        let scope = Scope::document(false, false, false, false);
        let key = |mut cache: Cache| {
            cache
                .plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:one")), None)
                .expect("a key")
        };
        let nowhere = Path::new("/nonexistent");
        let compiled = key(Cache::compiled(nowhere, "sha256:lock"));
        assert_eq!(
            compiled,
            key(Cache::at(nowhere, "sha256:lock", &rules_digest())),
            "the compiled constructor reads the compiled rule set"
        );
        assert_ne!(
            compiled,
            key(Cache::at(nowhere, "sha256:lock", "sha256:other-rules")),
            "the compiled constructor does not key on another rule set"
        );
        assert_ne!(
            compiled,
            key(Cache::compiled(nowhere, "sha256:other-lock")),
            "the compiled constructor keys on the lock it is given"
        );
    }

    /// The injected clock is a component of the key of a check that reads it.
    ///
    /// This is the hole [the register of open obligations](../../../../docs/spec/open-obligations.md) recorded. A windowed participation expectation
    /// compares a declared date against `ctx.now`, so two days are two verdicts,
    /// and a key that held one of them would serve yesterday's answer today.
    /// The `--no-cache` differential cannot catch that: it holds one value of
    /// the clock on both sides.
    #[test]
    fn two_days_are_two_keys_for_a_check_that_reads_the_clock() {
        let scope = Scope::document(false, false, true, false);
        let monday = cache()
            .plain_key(
                "r",
                1,
                scope,
                "a.md",
                &inputs(Some("sha256:one")),
                day("2026-08-12"),
            )
            .expect("a key");
        let tuesday = cache()
            .plain_key(
                "r",
                1,
                scope,
                "a.md",
                &inputs(Some("sha256:one")),
                day("2026-08-13"),
            )
            .expect("a key");
        assert_ne!(monday, tuesday, "the clock is not in the key");
    }

    /// And a check that does not read the clock keys the same on every day.
    ///
    /// The other half of the same property, and the reason the clock is keyed
    /// off the scope rather than added to every key: a rule that no calendar
    /// can move stays served from a cache when the date turns over.
    #[test]
    fn a_check_that_does_not_read_the_clock_keys_the_same_on_every_day() {
        let scope = Scope::document(false, false, false, false);
        let monday = cache().plain_key(
            "r",
            1,
            scope,
            "a.md",
            &inputs(Some("sha256:one")),
            day("2026-08-12"),
        );
        let tuesday = cache().plain_key(
            "r",
            1,
            scope,
            "a.md",
            &inputs(Some("sha256:one")),
            day("2026-08-13"),
        );
        assert_eq!(monday, tuesday);
        assert!(monday.is_some());
    }

    /// Two editions of one rule are two keys.
    ///
    /// The property a widened population rests on. `language.controlled.not_met`
    /// went to edition two when it started to read the facet in the `scent`
    /// role, and every other input of the key stayed equal: the corpus did not
    /// move, the lock did not move, and the documents did not move. A version
    /// that did not divide the key would serve edition one's verdict over every
    /// document the rule already read, and the widening would report nothing
    /// while every test of it passed on a cold run.
    #[test]
    fn two_editions_of_one_rule_are_two_keys() {
        let scope = Scope::document(true, false, false, false);
        let one = cache().plain_key("r", 1, scope, "a.md", &inputs(Some("sha256:one")), None);
        let two = cache().plain_key("r", 2, scope, "a.md", &inputs(Some("sha256:one")), None);
        assert!(one.is_some());
        assert_ne!(one, two);
    }

    /// Two prior versions of one document are two keys.
    ///
    /// The sharpest form of the question this whole module answers: can two
    /// states that must differ produce one key? A transition check reads the
    /// version that stood before the change, so a run whose change carries a
    /// different prior version reached a different verdict about the same
    /// current bytes. Every input the read set names is equal on both sides
    /// here, so nothing else in the key could tell them apart.
    #[test]
    fn two_prior_versions_are_two_keys_for_a_check_that_reads_one() {
        let scope = Scope::document(false, false, false, true);
        let key = |prior: Prior<'_>| {
            cache().key(
                "warrant.promoted",
                1,
                scope,
                "a.md",
                &inputs(Some("sha256:one")),
                None,
                Some(prior),
                Stated::NONE,
                None,
            )
        };
        let facets = Mapping::default();
        let states = [
            key(Prior::Unchanged),
            key(Prior::Added),
            key(Prior::Committed {
                digest: "sha256:before",
                facets: &facets,
                body_digest: &headwater_doc::BodyDigest::known("sha256:body"),
            }),
            key(Prior::Committed {
                digest: "sha256:another",
                facets: &facets,
                body_digest: &headwater_doc::BodyDigest::known("sha256:body"),
            }),
        ];
        for (index, state) in states.iter().enumerate() {
            assert!(state.is_some(), "state {index} lost its key");
            for other in &states[index + 1..] {
                assert_ne!(state, other, "two states of the prior version share a key");
            }
        }
    }

    /// The edge grain's reading of the prior version, on the same terms as the
    /// case above, plus the one state that grain adds: a run with no change is
    /// keyed, and it keys apart from every state a change can hand over
    /// (#1259). A key that wrote one value for all five would serve a stamp
    /// decided under one change to a run under another.
    #[test]
    fn five_states_of_the_declarer_prior_are_five_keys_at_edge_grain() {
        let scope = Scope::edge(false, false, true, false);
        let key = |prior: Option<Prior<'_>>| {
            cache().key(
                "relation.target.suspect",
                1,
                scope,
                "a.md\u{1f}governs\u{1f}tools/run.sh",
                &inputs(Some("sha256:one")),
                None,
                prior,
                Stated::NONE,
                Some("resolved"),
            )
        };
        let facets = Mapping::default();
        let states = [
            key(None),
            key(Some(Prior::Unchanged)),
            key(Some(Prior::Added)),
            key(Some(Prior::Committed {
                digest: "sha256:before",
                facets: &facets,
                body_digest: &headwater_doc::BodyDigest::known("sha256:body"),
            })),
            key(Some(Prior::Committed {
                digest: "sha256:another",
                facets: &facets,
                body_digest: &headwater_doc::BodyDigest::known("sha256:body"),
            })),
        ];
        for (index, state) in states.iter().enumerate() {
            assert!(state.is_some(), "state {index} lost its key");
            for other in &states[index + 1..] {
                assert_ne!(state, other, "two states of the declarer prior share a key");
            }
        }
    }

    /// A stated re-verification keys apart from none over one prior version
    /// at edge grain, so a run that states it is not served the verdict of
    /// one that did not (#1376). A scope that does not read the declarer
    /// writes no line for it, so its key does not move with the argument.
    #[test]
    fn a_stated_re_verification_keys_apart_at_edge_grain_and_nowhere_else() {
        let key = |scope: Scope, stated: Stated| {
            cache().key(
                "relation.target.suspect",
                1,
                scope,
                "a.md\u{1f}governs\u{1f}tools/run.sh",
                &inputs(Some("sha256:one")),
                None,
                Some(Prior::Unchanged),
                stated,
                Some("resolved"),
            )
        };
        // Each of the four statements alone, and none, are five keys: a run
        // that names the edge's target, or names the edge, is not served the
        // verdict of one that only re-verified the document (#1520), and a
        // run that asks for a baseline is not served the verdict of one that
        // does not (#2016).
        let states = [
            Stated::NONE,
            Stated {
                document: true,
                ..Stated::NONE
            },
            Stated {
                target: true,
                ..Stated::NONE
            },
            Stated {
                edge: true,
                ..Stated::NONE
            },
            Stated {
                baseline: true,
                ..Stated::NONE
            },
        ];
        let reads = Scope::edge(false, false, true, false);
        for (index, state) in states.iter().enumerate() {
            assert!(key(reads, *state).is_some(), "state {index} lost its key");
            for other in &states[index + 1..] {
                assert_ne!(
                    key(reads, *state),
                    key(reads, *other),
                    "{state:?} and {other:?}"
                );
            }
        }
        let ignores = Scope::edge(false, false, false, false);
        for state in states {
            assert_eq!(key(ignores, Stated::NONE), key(ignores, state), "{state:?}");
        }
    }

    /// A scope that declares the prior version and was handed none is not
    /// keyed, and one that declares nothing keys as it did before the input
    /// existed.
    #[test]
    fn a_prior_reading_scope_with_no_prior_is_not_keyed() {
        assert_eq!(
            cache().key(
                "warrant.promoted",
                1,
                Scope::document(false, false, false, true),
                "a.md",
                &inputs(Some("sha256:one")),
                None,
                None,
                Stated::NONE,
                None,
            ),
            None
        );
        // And the declaration divides the key, so a rule that reads no prior
        // version cannot be served an entry that one wrote.
        assert_ne!(
            cache().plain_key(
                "r",
                1,
                Scope::document(false, false, false, true),
                "a.md",
                &inputs(Some("sha256:one")),
                None
            ),
            cache().plain_key(
                "r",
                1,
                Scope::document(false, false, false, false),
                "a.md",
                &inputs(Some("sha256:one")),
                None
            )
        );
    }

    /// A scope that declares the clock and was handed none is not keyed.
    ///
    /// The same answer as an input with no digest, for the same reason: the
    /// alternative is a key that omits an input the instance read.
    #[test]
    fn a_clock_reading_scope_with_no_clock_is_not_keyed() {
        assert_eq!(
            cache().plain_key(
                "r",
                1,
                Scope::document(false, false, true, false),
                "a.md",
                &inputs(Some("sha256:one")),
                None
            ),
            None
        );
    }

    /// An input with no content hash produces no key, so its instance is
    /// evaluated on every run. The alternative is a key over a hash that does
    /// not exist, which is the correctness bug [the check layer](../../../../docs/spec/check-layer.md) names.
    #[test]
    fn an_input_with_no_digest_is_not_keyed() {
        assert_eq!(
            cache().plain_key(
                "r",
                1,
                Scope::document(false, false, false, false),
                "a.md",
                &inputs(None),
                None
            ),
            None
        );
    }

    /// Two bindings of one anchor are two keys, and the instance keeps a key.
    ///
    /// This is the component [HW-OBL-0117] is about. The identity of the
    /// instance is unchanged across the change that falsifies the verdict — the
    /// target string below is the same on both sides, because a path anchor
    /// normalizes to the text an author wrote and an unbound target falls back
    /// to it. Only the resolution moves.
    ///
    /// The second assertion is the half that the byte-identity differential
    /// cannot see and that no gate reports. Refusing a key would also separate
    /// the two verdicts, and it would leave every anchor edge evaluated on
    /// every run forever. This component divides a key and never withholds one.
    ///
    /// [HW-OBL-0117]: ../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md
    #[test]
    fn two_bindings_of_one_anchor_are_two_keys_and_neither_is_unkeyed() {
        let scope = Scope::edge(false, false, false, false);
        let target = "HW-SPEC-ai-integration\u{1f}governs\u{1f}.claude/hooks/lib.sh";
        let key = |resolution: Option<&str>| {
            cache().key(
                "relation.target.unresolved",
                1,
                scope,
                target,
                &inputs(Some("sha256:one")),
                None,
                None,
                Stated::NONE,
                resolution,
            )
        };

        let bound = key(Some("Anchor { normalized: \".claude/hooks/lib.sh\" }"));
        let gone = key(Some("Unbound(AnchorUnresolved { .. })"));
        assert_ne!(bound, gone, "the two states of one anchor share a key");
        assert!(bound.is_some(), "a resolved anchor lost its key");
        assert!(gone.is_some(), "an unresolved anchor lost its key");

        // And an instance that read no resolver keys as it did before this
        // component existed, which is what stops it from touching a scope that
        // reaches no anchor.
        assert_eq!(
            key(None),
            cache().plain_key(
                "relation.target.unresolved",
                1,
                scope,
                target,
                &inputs(Some("sha256:one")),
                None
            )
        );
    }

    /// A disabled cache computes no key at all, so `--no-cache` is a path that
    /// cannot read or write an entry rather than one that ignores what it read.
    #[test]
    fn a_disabled_cache_keys_nothing() {
        assert_eq!(
            Cache::disabled().plain_key(
                "r",
                1,
                Scope::document(false, false, false, false),
                "a.md",
                &inputs(Some("d")),
                None
            ),
            None
        );
    }
}
