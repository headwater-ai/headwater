// SPDX-License-Identifier: Apache-2.0
//! The agent-facing surface of the same library: MCP over a line of JSON.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md#mcp-server): "The
//! MCP server is the surface of the library that an agent reads." So the tools
//! here call the reads beside them and render with the same functions the CLI
//! renders with. Two renderings of one answer is the drift this repository
//! spends its comments on, and a client and a terminal reading different text
//! is that drift with a protocol in the middle.
//!
//! # Two classes, and a switch between them
//!
//! [AI integration](../../../../docs/spec/ai-integration.md#what-the-server-may-do-and-the-axis-that-decides-it)
//! lists three classes: query, working-tree write, and landed write. This
//! module registers the first, registers the second where the operator asked
//! for it, and can register the third under no argument at all. [AI integration](../../../../docs/spec/ai-integration.md) says why
//! the registration rather than the annotation is what carries the property:
//!
//! > "The protocol lets a server declare that a tool only reads. It also states
//! > that a client must not treat that declaration from an untrusted server as
//! > a guarantee… Where a class of tool is off, the server does not register
//! > it, so no handler exists to call. A property that a caller reads off a
//! > tool list is a hint. A property with no code path behind it is a
//! > guarantee."
//!
//! [`QUERY_CLASS`] and [`WRITE_CLASS`] are those closed lists, and
//! [`registered`] is the whole of what a switch decides. The `readOnlyHint`
//! annotation is emitted correctly on both, because a correct annotation costs
//! nothing and a client may use it — it is simply not what carries the
//! property.
//!
//! # What replaced "this server registers no tool that writes"
//!
//! That sentence was a property of the code until the write class arrived, and
//! four narrower ones stand in its place. Each is a code path rather than a
//! promise, and each is asserted in `tests/mcp.rs`.
//!
//! 1. **A server with no switch is the server that was here before.** With
//!    [`Server::writing`] at `None`, [`registered`] returns the eight reads, and
//!    no handler that writes exists to reach. The old property holds verbatim
//!    for the default shape, which is the shape a client reaches by connecting
//!    to a checkout nobody meant to change.
//! 2. **The landed-write class is reachable by no argument.** A commit, a push
//!    and a merge are refused by [AI integration](../../../../docs/spec/ai-integration.md) rather than by a flag, and no table
//!    here holds one. That is the row that mattered for the disclosure
//!    argument: an injected instruction needs an actuator, and a server that
//!    cannot land a change lends it none.
//! 3. **Every write leaves a record in the tree a human commits.** `new`
//!    appends a capture-cost reading that names the protocol as the surface of
//!    the run, so the reading and the document land in one diff. `fix` writes
//!    only what a finding derived under the fixability bar, and answers with
//!    the run *after* the write, so a patch that produced a document the checks
//!    reject reports it in the same answer.
//! 4. **No write tool accepts a document.** `headwater new` writes no
//!    `accepted_by` and no warrant of `accepted`, so neither does this.
//!    Under [AI integration's stop rule 5](../../../../docs/spec/ai-integration.md#the-stop-rules),
//!    an agent writes the stamp only where a named human reviews the pull
//!    request before the merge, and
//!    [HW-OBL-0108](../../../../docs/obligations/0108-an-agent-writes-the-acceptance-stamp-of-every-document-in-this-corpus.md)
//!    holds the count of stamps that agents typed. What this surface adds to
//!    that is nothing: there is no field for it in what the verb writes, so the
//!    stamp is still an edit a reader can see in a diff.
//!
//! # A write ends the walk, and every answer names the walk it comes from
//!
//! The corpus is walked once for each refresh, and every tool answers from the
//! walk the server holds ([HW-DR-0123](../../../../docs/decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md)).
//! [HW-OBL-0028](../../../../docs/obligations/0028-a-run-cannot-report-the-corpus-tree-because-nothing-computes.md)
//! measured what a stale walk costs: a server started before an edit reported
//! 28 findings where a fresh run reported 30, and its two answers were
//! identical across the edit. Three rules keep a long-lived server out of that
//! measurement.
//!
//! - **Every answer names its walk.** A read answer carries
//!   `_meta.headwater`: the census tree digest and the lock digest of the walk.
//!   The lock is there because a file under `.headwater/` moves what the checks
//!   read and not a census row.
//! - **A walk the server can see is stale says so.** `mcp/stale.rs` records the
//!   metadata of each file before a load begins, and each read compares the
//!   read set with that record. A difference fills `_meta.headwater.stale`, and
//!   the answer ends with a block that names `refresh`. The walk stays out of
//!   `structuredContent`, which the interface page binds to the verbs' bytes.
//! - **A walk the server knows is gone is never answered from.** `refresh`
//!   takes a new walk. A call that moves a byte of the checkout ends the walk,
//!   and the next call takes a new one first. A load that fails leaves the
//!   [`Session`] with no walk, and every call but `refresh` is refused with
//!   `-32000`, the remedy and the load error.
//!
//! Two halves of the write rule matter equally.
//!
//! - **The new walk follows the bytes and never the call.** A `fix` that found
//!   no patch to write, and a `new` that the scaffolder refused, leave the tree
//!   as the walk described it. Such a call is not a write, and the walk stays.
//! - **The writing call still answers from a fresh walk.** A write tool is a
//!   verb of the terminal, run in full, and the verb re-reads the tree it
//!   wrote before it reports. So the one answer that could have been stale is
//!   the one answer this server never gives from the old walk.
//!
//! A [`Walk`] owns one load, and [`Server`] is the immutable view of it that
//! one call reads. [`Session`] holds the walk and the loader that takes the
//! next one. The clock is not part of a walk: the server holds one date for its
//! life, and only `--now` at start-up sets another.
//!
//! # `check` runs the check layer, and its three inputs arrive rather than
//! being chosen here
//!
//! `check` is the one tool of the eight that runs the check layer rather than
//! reading the graph, so it needs a clock, a cache and a corpus walk. Every one
//! of those is a decision, and a tool that took them again would put a second
//! set of defaults behind a protocol. So none of the three is taken here.
//! [AI integration](../../../../docs/spec/ai-integration.md#what-a-check-tool-decides-and-where-each-decision-is-taken)
//! is where they are decided, and this is what the decisions come to in code.
//!
//! **The clock arrives.** [`Server::now`] is read once, when the server starts,
//! by the same two lines `headwater check` reads it with: `--now` where the
//! operator gave one, and the system date otherwise. A server whose host cannot
//! say what day it is does not start. Every result states the value, in all
//! four formats, because it is an input to the verdict.
//!
//! **There is no cache.** [`headwater_check::Cache::at`] reads a store in the
//! checkout and [`headwater_check::Cache::write`] puts it back, and a tool that
//! did the second thing would be a tool that writes. A cache that read and
//! never wrote is a third mode that no other caller of this engine has, which
//! is a second set of defaults reached by another road. So the run is
//! [`headwater_check::Cache::disabled`], and the invariant that makes that free
//! of consequence is the one [the check layer](../../../../docs/spec/check-layer.md) states: a cached run and an uncached run
//! write the same bytes, so refusing the cache costs time and never an answer.
//!
//! **There is no corpus walk in a call.** [`Server::census`] and
//! [`Server::graph`] are what the walk the server holds produced, and only
//! `refresh` or a write takes another. Every read answers from it, or from the
//! lock it was read under, so `check` costs no
//! walk that `route` does not. What it costs is one run of the check layer over
//! two structures already in memory.
//!
//! # The one argument is the format, and there is no default for it
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md) closes the set of output formats at four, and
//! [`headwater_adapter::render`] writes all four for the CLI and for this tool
//! alike. So the argument this tool takes is the one the CLI also takes at this
//! boundary, and the answer is byte-identical to `headwater check --format
//! <name>` over the same corpus at the same date. It is required rather than
//! defaulted: a default chosen here is a decision taken in a call site, which
//! is the thing this whole section exists to avoid.
//!
//! It takes no path. A run is over the whole corpus because coverage is
//! computed against the census as its denominator, and a report filtered to a
//! path would carry either that denominator with fewer findings under it or a
//! smaller one that no run evaluated. Both are a second answer about one
//! corpus.
//!
//! # A tool takes the arguments its verb takes, and no write decision is taken
//! here
//!
//! One string was enough for every read, and it is not enough for `new`, which
//! takes a kind, a title and a repeatable relation. So [`Tool`] carries a list
//! of [`Argument`] rather than one name, and a repeatable one arrives as an
//! array of strings. The member of each pair is written `<relation>=<identifier>`,
//! which is the form `headwater new --relates` takes, so a caller who read
//! [the engine architecture](../../../../docs/spec/engine-architecture.md) types the same string here.
//!
//! What the write tools do **not** take is the whole of the argument. `fix`
//! takes a format and nothing else: no clock, because the server holds one for
//! its life; no root, because the checkout is the one the server was started
//! over; and no path, for the reason `check` takes none. `new` takes no clock
//! either. Every one of those is a decision the CLI takes at its own boundary,
//! and a tool that took one again would be a second set of defaults behind a
//! protocol.
//!
//! [`Writing`] is how that stays true. It holds the two verbs as functions the
//! caller supplies, so the run behind a tool call is the run behind the
//! terminal invocation and not a second composition of the same parts. The
//! result comes back as [`Written`]: the two streams every verb of this engine
//! writes, held rather than printed, and a statement of whether a byte landed.
//! The account and the artifact reach a client as two content blocks, in that
//! order, so the artifact block is the bytes the terminal reads on standard
//! output.
//!
//! There is no cache in either class. A write tool has a root, so the reason
//! `check` gives — that a cache write is a write this server does not do — no
//! longer covers it. What covers it is the invariant [the check layer](../../../../docs/spec/check-layer.md) carries: a cached
//! run and an uncached run write the same bytes, so refusing the cache costs
//! time and never an answer. One rule for the whole server is worth more than a
//! second mode reached by a switch.
//!
//! # The transport
//!
//! One JSON object per line, in and out. That is the framing MCP's stdio
//! transport fixes, and it is the framing that makes a server testable without
//! a process: [`respond`] takes the text of a request and returns the text of a
//! response, and [`serve`] is the loop around it.

mod stale;

use crate::explain::Answer as Explained;
use crate::{Budget, Resolved, Surface};
use headwater_adapter::{Format, Subject};
use headwater_census::census::Census;
use headwater_check::{Cache, Context, Declared};
use headwater_graph::Graph;
use headwater_yaml::json::Json;
use headwater_yaml::{Mapping, Value};

/// The protocol version this server implements.
///
/// Stated as a constant rather than echoed from the client's request. A server
/// that echoed whatever arrived would claim conformance to a revision it has
/// never seen, which is the same class of statement as a register that reports
/// an obligation as verified because a control names it.
const PROTOCOL: &str = "2024-11-05";

/// What one walk answers from, fixed when the walk was taken.
///
/// Every field here is a value some caller decided at its own boundary and
/// handed over. A server that reached for one of them itself — a clock, a
/// cache, a second walk of the corpus — would be the second set of defaults the
/// module comment refuses. Nothing here is mutable, which is why two calls over
/// one session answer the same bytes.
pub struct Server<'a> {
    /// The graph reads: five of the eight tools are a projection of this.
    pub surface: Surface<'a>,
    /// What the walk before start-up produced. The surface reads it too, and it
    /// is here as well because a check run takes it as its denominator.
    pub census: &'a Census,
    /// The edges that walk produced, for the same two readers.
    pub graph: &'a Graph,
    /// The repository root the walk read, which is `--root`. The `explain`,
    /// `related` and `governing_docs_for_path` tools read a path argument
    /// against it, so `./x`, `a/../x` and an absolute path under it answer
    /// what `x` answers (#1227, #1249). It is the root the server was started
    /// over and never a tool argument.
    pub root: &'a std::path::Path,
    /// The corpus roots under `root`, as the consumer declaration names them
    /// (#2105). The walk follows each one when it is a symlink, so a path tool
    /// reads a path under it as inside the repository wherever it leads
    /// (#1249).
    pub corpus_roots: &'a [String],
    /// The declarations one run of the check layer reads, out of the committed
    /// lock.
    pub declared: Declared<'a>,
    /// The identifier claim store, read off the tree at start-up beside the
    /// census. A check run takes it as an input, and this server holds it for
    /// the reason it holds the census: one read, so every tool answers over one
    /// state of the tree.
    pub claims: &'a headwater_check::claim::Claims,
    /// What git ignores under the corpus, which the `route` tool drops from
    /// the ungoverned paths it names, as `headwater route` does (#1161). This
    /// crate runs no version control command, so the caller reads git. It is
    /// a function rather than a list read at start-up, because a route that
    /// names no ungoverned path runs no git command (#953), and the tool
    /// keeps that property of the verb.
    pub ignored: &'a dyn Fn() -> headwater_graph::scope::Ignored,
    /// The taxonomy package and its version, which every rendered report
    /// states beside the lock digest.
    pub package: &'a str,
    pub version: &'a str,
    /// The clock, read once when the server started, and reported in every
    /// result. A protocol call has no boundary of its own to read one at, and a
    /// tool argument would let a caller pick the date that answers the way it
    /// wanted.
    pub now: Context,
    /// The working-tree write class, where the operator asked for it.
    ///
    /// `None` is the default shape, and it is the whole of the old property: no
    /// tool that writes is registered, so no handler that writes exists to
    /// reach. [AI integration](../../../../docs/spec/ai-integration.md) fixes the default, because a client may connect to a
    /// checkout that the user did not intend to change.
    pub writing: Option<Writing<'a>>,
    /// What the `check` tool runs to check the tree as it is now. `headwater
    /// mcp` runs its own executable, and a test runs the check layer in its own
    /// process, because a test binary is not `headwater` (#1880, PR #1943).
    pub rerun: Rerun,
    /// The read set of this walk beside the corpus root, which a later call
    /// stats to see whether the walk is gone (#2195).
    pub watched: Watched<'a>,
}

/// What one walk read, as the stale detector stats it (#2195).
///
/// The corpus roots come from [`Server::corpus_roots`]. This holds the two
/// things those roots do not say: which paths under it the walk excluded, and
/// which paths beside it the walk read.
#[derive(Clone, Copy, Default)]
pub struct Watched<'a> {
    /// Each declared exclusion and its reason, as the consumer declaration
    /// states them. A file under an exclusion is not read as content, so an
    /// edit to it does not make the walk stale.
    pub exclusions: &'a [(String, String)],
    /// Each path outside the corpus root that the walk read, relative to the
    /// repository root: a file, or a directory read whole. `headwater mcp`
    /// names `.headwater` and each pinned export. [`CACHE_DIR`] is never read
    /// as part of a directory here, because a terminal `headwater check`
    /// writes it.
    pub beside: &'a [String],
}

/// The directory a terminal `headwater check` writes its cache under. A
/// change there is not a change to anything a walk read, because the walk
/// leaves the folder out (#2916).
pub use headwater_census::walk::CACHE_DIR;

/// What the `check` tool runs to check the tree as it is now (#1880, round 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rerun {
    /// The server's own executable, as `headwater check --no-cache --now
    /// <the server's date>`. This is what `headwater mcp` runs.
    #[default]
    Executable,
    /// The check layer in this process, over the walk the server took when it
    /// started, at the server's date. It writes the bytes the executable writes
    /// over a tree that did not change, and it is the seam a test uses.
    InProcess,
}

/// The two verbs of the working-tree write class, as the caller runs them.
///
/// Held as functions rather than built here. A write needs a root, a
/// scaffolder, a clock and a walk after the write, and every one of those is a
/// decision the CLI takes at its own boundary. A module that reached for them
/// would be the second set of defaults this whole file exists to refuse.
#[derive(Clone, Copy)]
pub struct Writing<'a> {
    /// `headwater new <kind> --title <text> [--relates <relation>=<identifier>]`.
    #[allow(clippy::type_complexity)]
    pub scaffold: &'a dyn Fn(&str, &str, &[(String, String)]) -> Result<Written, String>,
    /// `headwater check --fix --format <format>`.
    pub fix: &'a dyn Fn(Format) -> Result<Written, String>,
}

/// What a verb wrote, held rather than printed.
///
/// [AI integration](../../../../docs/spec/ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind)
/// fixes two streams and a status for every verb of this engine: "Standard
/// output carries the one artifact… Standard error carries the account of what
/// the engine did." A protocol call has one result rather than two streams, so
/// the two arrive as two content blocks and keep their separation.
pub struct Written {
    /// What the terminal reads on standard error: what was written, and what
    /// refused the patch it was offered.
    pub account: String,
    /// What the terminal reads on standard output, byte for byte.
    pub artifact: String,
    /// Whether a byte of the checkout moved.
    ///
    /// The new walk follows this rather than the call. A verb that refused, or
    /// that found nothing to write, leaves the tree as the walk described
    /// it, and such a call is not a write.
    pub landed: bool,
    /// The status, which is the third term of the same contract.
    ///
    /// It reaches a client as `isError`, so a run that wrote a document and
    /// failed to record its capture-cost reading is reported as the partial
    /// result it is, rather than as a success with a line of prose about it.
    pub ok: bool,
}

/// One walk of the corpus, owned, which a session answers from until the next
/// one (#2195).
///
/// [`Server`] borrows what a walk produced, so the walk itself has to live
/// somewhere that a refresh can replace. A type that owns the load implements
/// this and hands the view to the session for one call at a time. `headwater
/// mcp` owns its load in `headwater-api`, and a test hands over a [`Server`] it
/// built, which implements this by handing over itself.
pub trait Walk {
    /// Call `answer` with the view this walk answers from.
    fn view(&self, answer: &mut dyn FnMut(&Server<'_>));
}

impl Walk for Server<'_> {
    fn view(&self, answer: &mut dyn FnMut(&Server<'_>)) {
        answer(self);
    }
}

impl<W: Walk + ?Sized> Walk for &W {
    fn view(&self, answer: &mut dyn FnMut(&Server<'_>)) {
        (**self).view(answer);
    }
}

/// What takes a new walk of the tree, or says in a sentence why it could not.
pub type Load<'l> = dyn Fn() -> Result<Box<dyn Walk + 'l>, String> + 'l;

/// What a server holds between two messages: the walk it answers from, and the
/// loader that takes the next one.
///
/// The walk is the only thing here that a message can change, and each change
/// replaces it whole. Nothing inside one walk is mutable, which is why two
/// reads over one walk answer the same bytes.
pub struct Session<'l> {
    /// The repository root, which every walk reads and every stamp scans.
    root: std::path::PathBuf,
    load: Box<Load<'l>>,
    /// Whether the working-tree write class is registered. The first walk
    /// fixes it, because a client reads the tool list once.
    writes: bool,
    /// The walk every call answers from, or `None` where the last load
    /// failed. A session with no walk answers from no other.
    walk: Option<Box<dyn Walk + 'l>>,
    /// What the walk held read, or what the last walk that loaded read.
    record: stale::Record,
    /// Why there is no walk, in the words a refusal quotes.
    failed: Option<String>,
    /// The tool whose call moved a byte since the walk was taken. The next
    /// call takes a new walk first.
    moved: Option<&'static str>,
}

impl<'l> Session<'l> {
    /// The first walk, through `first`, which reports a refusal in the
    /// caller's own type: `headwater mcp` prints a refused start-up load and
    /// exits 1, and that is not a state of the session. Every later walk is
    /// `load`.
    pub fn open<E>(
        root: &std::path::Path,
        load: Box<Load<'l>>,
        first: impl FnOnce() -> Result<Box<dyn Walk + 'l>, E>,
    ) -> Result<Session<'l>, E> {
        // Before the load starts, so an edit made while it runs is seen.
        let stamp = stale::Stamp::take(root);
        let walk = first()?;
        let (writes, record) = observed(&*walk, stamp);
        Ok(Session {
            root: root.to_path_buf(),
            load,
            writes,
            walk: Some(walk),
            record,
            failed: None,
            moved: None,
        })
    }

    /// Take a new walk, or hold none and say why.
    fn walk_again(&mut self) -> Result<(), String> {
        let stamp = stale::Stamp::take(&self.root);
        self.moved = None;
        match (self.load)() {
            Ok(walk) => {
                self.record = observed(&*walk, stamp).1;
                self.walk = Some(walk);
                self.failed = None;
                Ok(())
            }
            Err(why) => {
                self.walk = None;
                Err(why)
            }
        }
    }

    /// The `refresh` tool: a new walk, and what moved between the two.
    ///
    /// A load that fails is the answer, as a failed tool result, and the
    /// session then holds no walk: every other tool is refused until a refresh
    /// loads. The walk before is never answered from again, because the
    /// refresh was asked for on the ground that it is gone.
    fn refresh(&mut self) -> Json {
        let before = self.record.clone();
        if let Err(why) = self.walk_again() {
            self.failed = Some(format!("The last `refresh` did not load: {why}"));
            return blocks(
                &[format!(
                    "refresh did not load the corpus, so this server holds no walk now and \
                     refuses every other tool until a refresh loads. The load refused: {why}\n"
                )],
                false,
            );
        }
        let (Some(walk), record) = (&self.walk, &self.record) else {
            return blocks(&["refresh loaded and holds no walk\n".to_string()], false);
        };
        let mut result = None;
        walk.view(&mut |server| {
            let changed = stale::changed(&before, record, server);
            let side = |identity: &stale::Identity| {
                Json::object([
                    ("tree", Json::string(identity.tree.clone())),
                    ("lock", Json::string(identity.lock.clone())),
                ])
            };
            let mut text = format!(
                "refresh walked the tree again.\n  before  tree {}  lock {}\n  after   tree {}  lock \
                 {}\n",
                before.identity.tree,
                before.identity.lock,
                record.identity.tree,
                record.identity.lock
            );
            match changed.is_empty() {
                true => text.push_str("No path the walk reads moved.\n"),
                false => {
                    text.push_str(&format!("{} path(s) moved:\n", changed.len()));
                    for path in &changed {
                        text.push_str(&format!("  {path}\n"));
                    }
                }
            }
            let mut answer = blocks(&[text], true);
            if let Json::Object(members) = &mut answer {
                members.push((
                    "structuredContent".to_string(),
                    Json::object([
                        ("before", side(&before.identity)),
                        ("after", side(&record.identity)),
                        (
                            "changed",
                            Json::Array(changed.iter().map(|p| Json::string(p.clone())).collect()),
                        ),
                    ]),
                ));
            }
            // An edit made while the load ran is stale already, and says so.
            named(&mut answer, record, &stale::Stale::of(server, &record.stamp), true);
            result = Some(answer);
        });
        result.unwrap_or_else(|| blocks(&["refresh loaded and holds no walk\n".to_string()], false))
    }
}

/// Whether a walk registers the write class, and the record of it.
fn observed(walk: &dyn Walk, stamp: stale::Stamp) -> (bool, stale::Record) {
    let mut stamp = Some(stamp);
    let mut out = (false, stale::Record::default());
    walk.view(&mut |server| {
        let mut stamp = stamp.take().unwrap_or_default();
        stamp.cover(server);
        out = (server.writing.is_some(), stale::Record::of(server, stamp));
    });
    out
}

/// Name the walk behind a read answer in `_meta.headwater`, and append a block
/// that names `refresh` where the walk is stale and `notice` is set.
///
/// The walk goes in `_meta` and never in `structuredContent`, because the
/// interface page binds the structured content of `route`,
/// `governing_docs_for_path` and `kinds` to the bytes their verbs write. The
/// notice is the last block, so the first block keeps its bytes for a client
/// that reads only that one.
fn named(result: &mut Json, record: &stale::Record, stale: &stale::Stale, notice: bool) {
    let Json::Object(members) = result else {
        return;
    };
    if notice && !stale.is_empty() {
        if let Some((_, Json::Array(content))) =
            members.iter_mut().find(|(key, _)| key == "content")
        {
            content.push(Json::object([
                ("type", Json::string("text")),
                ("text", Json::string(notice_text(stale))),
            ]));
        }
    }
    let paths =
        |list: &[String]| Json::Array(list.iter().map(|p| Json::string(p.clone())).collect());
    let stale_member = match stale.is_empty() {
        true => Json::Raw("null".to_string()),
        false => Json::object([
            ("changed", paths(&stale.changed)),
            ("added", paths(&stale.added)),
            ("deleted", paths(&stale.deleted)),
        ]),
    };
    members.push((
        "_meta".to_string(),
        Json::object([(
            "headwater",
            Json::object([
                ("tree", Json::string(record.identity.tree.clone())),
                ("lock", Json::string(record.identity.lock.clone())),
                ("stale", stale_member),
            ]),
        )]),
    ));
}

/// The sentence a stale answer ends with.
fn notice_text(stale: &stale::Stale) -> String {
    const SHOWN: usize = 5;
    let labeled: Vec<String> = stale
        .changed
        .iter()
        .map(|path| format!("edited {path}"))
        .chain(stale.added.iter().map(|path| format!("added {path}")))
        .chain(stale.deleted.iter().map(|path| format!("deleted {path}")))
        .collect();
    let mut named = labeled
        .iter()
        .take(SHOWN)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if labeled.len() > SHOWN {
        named.push_str(&format!(", and {} more", labeled.len() - SHOWN));
    }
    format!(
        "This answer is from the walk this server took before {} file(s) it reads changed on \
         disk ({named}). Call `refresh` to walk the tree again, then ask again.\n",
        stale.count()
    )
}

impl Server<'_> {
    /// What every report of this server states about the run behind it.
    fn subject<'a>(&'a self, now: &'a str) -> Subject<'a> {
        Subject {
            package: self.package,
            version: self.version,
            lock: self.declared.lock,
            now,
        }
    }
}

/// One argument of one tool.
pub struct Argument {
    pub name: &'static str,
    pub description: &'static str,
    /// A call that omits it is refused by name. Every read takes exactly one
    /// required argument, which is what makes the schema of a read what it was.
    pub required: bool,
    /// It arrives as an array of strings rather than as one string.
    ///
    /// A caller that sent a bare string is refused with the shape named. Two
    /// accepted shapes for one argument is a second reading of one request, and
    /// the engine refuses those everywhere else.
    pub repeatable: bool,
}

impl Argument {
    /// One string, and a call without it is refused.
    pub const fn required(name: &'static str, description: &'static str) -> Argument {
        Argument {
            name,
            description,
            required: true,
            repeatable: false,
        }
    }

    /// A list of strings, and an absent list is an empty one.
    pub const fn repeatable(name: &'static str, description: &'static str) -> Argument {
        Argument {
            name,
            description,
            required: false,
            repeatable: true,
        }
    }
}

/// One tool of one class.
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub arguments: &'static [Argument],
    /// Whether a call may move a byte of the checkout. It decides the
    /// annotations, and nothing else reads it: what a handler does is what the
    /// handler does.
    pub writes: bool,
}

impl Tool {
    /// The one argument a read takes, for a caller that holds a tool and wants
    /// the name to put a value under.
    pub fn only(&self) -> &'static Argument {
        &self.arguments[0]
    }
}

/// The spellings of a path that `explain`, `related` and
/// `governing_docs_for_path` answer, as their argument descriptions state
/// them. All three read a path through `headwater_census::walk::within`, so
/// one sentence describes all three, and it is written once so that the three
/// cannot drift apart
/// ([#1314](https://github.com/headwater-ai/headwater/issues/1314)).
/// `docs/interfaces/headwater-mcp.md` is the contract this text follows.
macro_rules! path_spellings {
    () => {
        "A path relative to the repository root, not to the working directory of the \
         server. `./x`, a path whose `.` and `..` segments stay inside the repository \
         (such as `d/../x`), and the absolute path under the repository root each get \
         the answer that `x` gets. A path that leaves the repository, by `..`, as an \
         absolute path elsewhere, or through a symlink that leads out, gets the one \
         answer that it is outside this repository."
    };
}

/// [AI integration](../../../../docs/spec/ai-integration.md)'s query class: it changes nothing, and it is always registered.
pub const QUERY_CLASS: [Tool; 8] = [
    Tool {
        name: "route",
        description: "Resolve a task description to the documents that govern it, as pointers: \
                      paths and one-line summaries, never content. Silent when nothing matches, \
                      because a wrong pointer costs more than a missing one.",
        arguments: &[Argument::required(
            "task",
            "What you are about to do, in your own words.",
        )],
        writes: false,
    },
    Tool {
        name: "explain",
        description: "Why this document is the kind it is: the shelf that matched, the rule that \
                      fired, the purpose it serves, and what is consequently required of it.",
        arguments: &[Argument::required(
            "target",
            concat!(
                "An identifier as a document declares it, or a path. ",
                path_spellings!()
            ),
        )],
        writes: false,
    },
    Tool {
        name: "related",
        description: "What this document points at and what points at it, with the cue at each \
                      edge and which end governs the reading.",
        arguments: &[Argument::required(
            "target",
            concat!(
                "An identifier as a document declares it, or a path. ",
                path_spellings!()
            ),
        )],
        writes: false,
    },
    Tool {
        name: "resolve_identifier",
        description: "The document an identifier names, or the untyped document that carries it \
                      verbatim where no typed document does.",
        arguments: &[Argument::required(
            "id",
            "An identifier, as a document declares it.",
        )],
        writes: false,
    },
    Tool {
        name: "governing_docs_for_path",
        description: "The documents that govern a path in the repository, through a declared \
                      governance edge onto that path.",
        arguments: &[Argument::required("path", path_spellings!())],
        writes: false,
    },
    Tool {
        name: "check",
        description: "Run every check over the whole corpus and report what this run found: the \
                      taxonomy it read, the date it evaluated against, the coverage, and each \
                      finding with its remediation. The bytes are those of `headwater check \
                      --format <format>` over the same corpus at the same date. It writes \
                      nothing, and it uses no cache.",
        arguments: &[Argument::required(
            "format",
            "One of `text`, `json`, `sarif`, `markdown`. `text` is the whole report in the \
             engine's own words, `markdown` is the findings as a job summary, `sarif` is a check \
             run, and `json` is the finding shape itself. There is no default: the vocabulary is \
             the caller's to choose.",
        )],
        writes: false,
    },
    Tool {
        name: "kinds",
        description: "The kinds of document this repository's taxonomy keeps, read from its \
                      lock: for each kind a document can be, its parent, its purpose and the \
                      questions that purpose answers, the shelf that carries it, the facets and \
                      sections it requires after inheritance, and the `headwater new` command for \
                      it, which can still refuse and name what it needs. An abstract kind gets no entry of its own. Each entry says when \
                      to write one, as the kind or its nearest ancestor declares it in \
                      `write_when`, or says that the taxonomy declares nothing. The bytes are those of \
                      `headwater taxonomy kinds` over the same lock. It writes nothing.",
        arguments: &[Argument::required(
            "format",
            "One of `text`, `json`. `text` is the report in the engine's own words, and `json` \
             is the same content as one document, which also arrives as structuredContent. \
             There is no default: the vocabulary is the caller's to choose.",
        )],
        writes: false,
    },
    Tool {
        name: "refresh",
        description: "Walk the tree again, and answer every later call from the new walk. Every \
                      other read answers from the walk this server holds and names it in \
                      `_meta.headwater`: the tree digest, the lock digest, and `stale`, which is \
                      null while no file the walk read has changed on disk and otherwise lists \
                      each path edited, added and deleted since. A stale answer also ends with a \
                      block that names this tool. The answer states the tree and lock digests \
                      before and after and each path that moved. A refresh that cannot load \
                      answers the load error, and every other tool is then refused until a \
                      refresh loads. It writes nothing.",
        arguments: &[],
        writes: false,
    },
];

/// [AI integration](../../../../docs/spec/ai-integration.md)'s working-tree write class, registered only where the operator asked
/// for it.
///
/// Both tools are the verb of the same name, run in full over the checkout the
/// server was started in. Neither takes a clock, a root or a path, for the
/// reasons the module comment states. The third class of [AI integration](../../../../docs/spec/ai-integration.md) — a commit, a
/// push, a merge — has no table here and no switch that would reach one.
pub const WRITE_CLASS: [Tool; 2] = [
    Tool {
        name: "new",
        description: "Scaffold a document of a kind into this working tree: the placement its \
                      shelf dictates, the front matter its facets require, the sections its \
                      contract requires, an identifier under its scheme, and the edges the \
                      taxonomy assigns to a scaffold or an agent. An edge an agent writes is \
                      accepted by the review of the pull request that carries it, and not by \
                      this tool. It writes what `headwater new` writes. It \
                      decides everything before it writes anything, it never overwrites a \
                      document, and it refuses rather than guessing. It writes no acceptance: no \
                      field it fills records that a human accepted the result, because acceptance \
                      is a human act. The run appends one capture-cost reading naming this \
                      protocol as its surface, so the reading and the document land in one diff. \
                      A call that writes a document ends the walk this server holds, and the \
                      next call answers from a new walk.",
        arguments: &[
            Argument::required(
                "kind",
                "The kind to scaffold, as the taxonomy names it. Call `explain` on a document of \
                 the kind, or read the refusal, which names every kind this taxonomy declares.",
            ),
            Argument::required(
                "title",
                "The document's own name. The file name and the facet in the `name` role both \
                 come from it, and this engine invents neither.",
            ),
            Argument::repeatable(
                "relates",
                "An edge to declare, written `<relation>=<target>`, which is the form \
                 `headwater new --relates` takes. The target is an identifier, or a path or \
                 pattern where the relation admits an anchor such as `code_path`. A list, and an \
                 absent list is no edge. The verb writes a relation the taxonomy assigns to a \
                 scaffold or an agent, and refuses one it assigns to another creator, an end the \
                 relation forbids, and a target that binds to nothing, such as a `governs` \
                 pattern that matches no entry.",
            ),
        ],
        writes: true,
    },
    Tool {
        name: "fix",
        description: "Write the patch that rides with each finding of a run, in this working \
                      tree, then report the run after the write. A finding carries a patch only \
                      where the remedy is mechanical and total, and a finding an author \
                      suppressed carries none. Every patch is held against the bytes it names and \
                      every result is read back, so a document whose shape this engine guessed \
                      wrong is refused with nothing written for that file. The bytes are those of \
                      `headwater check --fix --format <format>`, and the account of what was \
                      written is the first content block. A call that wrote a file ends the \
                      walk this server holds, and the next call answers from a new walk. A call \
                      that found no patch to write keeps the walk.",
        arguments: &[Argument::required(
            "format",
            "One of `text`, `json`, `sarif`, `markdown`, on the same terms `check` takes it. \
             There is no default.",
        )],
        writes: true,
    },
];

/// What this server registers, which is the whole of what a switch decides.
///
/// The query class always, and the write class where the operator started the
/// server with it. A tool outside both reaches no handler, and there is no
/// third list for it to be in.
pub fn registered(server: &Server<'_>) -> Vec<&'static Tool> {
    listed(server.writing.is_some())
}

/// [`registered`], from the one fact it reads.
fn listed(writes: bool) -> Vec<&'static Tool> {
    let mut out: Vec<&'static Tool> = QUERY_CLASS.iter().collect();
    if writes {
        out.extend(WRITE_CLASS.iter());
    }
    out
}

/// Answer one request, or `None` where the message is a notification.
///
/// A notification carries no `id` and takes no response, which is the protocol's
/// rule and not a shortcut: a server that answered one would put a message on
/// the wire that no client is reading.
pub fn respond(session: &mut Session<'_>, request: &str) -> Option<String> {
    replied(request, |method, message| match method {
        // The table is a fact about the registration and not about the tree, so
        // a server with no walk still answers it. What it may not do is call one.
        "tools/list" => Some(Ok(Json::object([("tools", tools(session.writes))]))),
        "tools/call" => Some(called(session, message)),
        _ => None,
    })
}

/// The answer to one request, with `tool` for the methods about tools. The
/// handshake and the unknown method are the same for each server.
fn replied(
    request: &str,
    tool: impl FnOnce(&str, &Mapping) -> Option<Result<Json, Failure>>,
) -> Option<String> {
    let parsed = headwater_yaml::load(request).ok()?;
    let message = parsed.value.as_map()?;
    let method = scalar(message, "method").unwrap_or_default();
    // A message with no `id` is a notification, and the `?` is the return.
    // `notifications/initialized` is the one this server receives, and any
    // other is ignored on the same rule.
    let id = raw(&message.get("id")?.value);

    let result = match method.as_str() {
        "initialize" => Ok(Json::object([
            ("protocolVersion", Json::string(PROTOCOL)),
            (
                "capabilities",
                Json::object([("tools", Json::object([("listChanged", Json::Bool(false))]))]),
            ),
            (
                "serverInfo",
                Json::object([
                    ("name", Json::string("headwater")),
                    ("version", Json::string(headwater_resolve::release::ENGINE)),
                ]),
            ),
        ])),
        // The protocol's own code for a method a server does not implement.
        // Every tool of AI integration's (docs/spec/ai-integration.md) landed-write class arrives here or at the tool
        // refusal below, because no handler for one exists to reach.
        other => tool(other, message).unwrap_or_else(|| {
            Err(Failure {
                code: -32601,
                message: format!("`{other}` is not a method this server implements"),
            })
        }),
    };

    Some(match result {
        Ok(result) => Json::object([
            ("jsonrpc", Json::string("2.0")),
            ("id", Json::Raw(id)),
            ("result", result),
        ])
        .render(),
        Err(failure) => Json::object([
            ("jsonrpc", Json::string("2.0")),
            ("id", Json::Raw(id)),
            (
                "error",
                Json::object([
                    ("code", Json::Raw(failure.code.to_string())),
                    ("message", Json::string(failure.message)),
                ]),
            ),
        ])
        .render(),
    })
}

/// A JSON-RPC error, at the protocol's own codes.
struct Failure {
    code: i32,
    message: String,
}

/// The refusal a server with no walk answers every call but `refresh` with.
///
/// `-32000` is the first of the range JSON-RPC reserves for a server to define,
/// which is what this is: the request is well formed and the server holds no
/// walk to answer it from. The message names `refresh` and quotes the load
/// error, because a caller that reads only this line is owed the remedy and
/// the cause.
fn unwalked(why: &str) -> Failure {
    Failure {
        code: -32000,
        message: format!(
            "this server holds no walk of the corpus, so it answers nothing, and never from the \
             walk it held before. {why}. Correct what the load refused, then call `refresh`, \
             which walks the tree again"
        ),
    }
}

/// What one tool call produced.
///
/// The tool name rides with the result because a later walk names the call
/// that moved the tree, where that walk fails to load.
struct Answer {
    tool: &'static str,
    result: Json,
    landed: bool,
    /// Whether the tool is of the write class. A write answers from the verb's
    /// own walk after the write, so it names no walk of this server's.
    writes: bool,
}

/// One `tools/call`, over the walk the session holds.
///
/// `refresh` is answered here, before a tool is looked up, because it is the
/// one call that replaces the walk rather than reading it. A call after a
/// write takes a new walk first. A session with no walk refuses every other
/// call.
fn called(session: &mut Session<'_>, message: &Mapping) -> Result<Json, Failure> {
    let name = message
        .get("params")
        .and_then(|node| node.value.as_map())
        .and_then(|params| scalar(params, "name"))
        .unwrap_or_default();
    if name == "refresh" {
        return Ok(session.refresh());
    }
    if let Some(tool) = session.moved {
        if let Err(why) = session.walk_again() {
            session.failed = Some(format!(
                "`{tool}` moved a byte of the tree, and the walk after it did not load: {why}"
            ));
        }
    }
    let (Some(walk), record) = (&session.walk, &session.record) else {
        let why = session.failed.as_deref().unwrap_or("The last load failed");
        return Err(unwalked(why));
    };
    let mut answered = None;
    walk.view(&mut |server| {
        answered = Some(call(server, &record.stamp, message).map(|mut answer| {
            if !answer.writes {
                // `check` over the server's own executable reads the tree as
                // it is now, so a notice that its answer is old would be false.
                let now = answer.tool == "check" && server.rerun == Rerun::Executable;
                let stale = stale::Stale::of(server, &record.stamp);
                named(&mut answer.result, record, &stale, !now);
            }
            answer
        }));
    });
    let answer = answered.unwrap_or_else(|| Err(unviewed()))?;
    if answer.landed {
        session.moved = Some(answer.tool);
    }
    Ok(answer.result)
}

/// The refusal for a walk that handed the session no view, which no walk of
/// this engine does. Answered rather than unwrapped, for the reason an
/// unimplemented tool is answered.
fn unviewed() -> Failure {
    Failure {
        code: -32603,
        message: "the walk this server holds handed it nothing to answer from".to_string(),
    }
}

fn tools(writes: bool) -> Json {
    Json::Array(
        listed(writes)
            .into_iter()
            .map(|tool| {
                let required: Vec<Json> = tool
                    .arguments
                    .iter()
                    .filter(|argument| argument.required)
                    .map(|argument| Json::string(argument.name))
                    .collect();
                Json::object([
                    ("name", Json::string(tool.name)),
                    ("description", Json::string(tool.description)),
                    (
                        "inputSchema",
                        Json::object([
                            ("type", Json::string("object")),
                            (
                                "properties",
                                Json::Object(
                                    tool.arguments
                                        .iter()
                                        .map(|argument| {
                                            let shape = match argument.repeatable {
                                                false => vec![("type", Json::string("string"))],
                                                true => vec![
                                                    ("type", Json::string("array")),
                                                    (
                                                        "items",
                                                        Json::object([(
                                                            "type",
                                                            Json::string("string"),
                                                        )]),
                                                    ),
                                                ],
                                            };
                                            let mut members = shape;
                                            members.push((
                                                "description",
                                                Json::string(argument.description),
                                            ));
                                            (argument.name.to_string(), Json::object(members))
                                        })
                                        .collect(),
                                ),
                            ),
                            ("required", Json::Array(required)),
                        ]),
                    ),
                    (
                        // Correct, and not what carries the property. AI integration (docs/spec/ai-integration.md): a
                        // client must not treat this declaration from an
                        // untrusted server as a guarantee. The registration
                        // above is what a caller may rely on.
                        "annotations",
                        Json::object([
                            ("readOnlyHint", Json::Bool(!tool.writes)),
                            ("destructiveHint", Json::Bool(tool.writes)),
                        ]),
                    ),
                ])
            })
            .collect(),
    )
}

fn call(server: &Server<'_>, stamp: &stale::Stamp, message: &Mapping) -> Result<Answer, Failure> {
    let surface = &server.surface;
    let params = message
        .get("params")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| Failure {
            code: -32602,
            message: "a call names a tool and its arguments".to_string(),
        })?;
    let name = scalar(params, "name").unwrap_or_default();
    let arguments = params.get("arguments").and_then(|node| node.value.as_map());

    let known = registered(server);
    let tool = known
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| {
            // The message names the tools that exist, because a client that
            // asked for a tool this server does not carry is owed the reason
            // rather than a bare refusal. There are two reasons, and they are
            // different facts: a switch the operator did not give, and a class
            // AI integration (docs/spec/ai-integration.md) refuses outright.
            let names: Vec<&str> = known.iter().map(|tool| tool.name).collect();
            let why = match server.writing.is_some() {
                false => {
                    "and it registers no tool that writes. The working-tree write class is off, \
                     and `headwater mcp --write` is what registers `new` and `fix`. A tool that \
                     lands a change — a commit, a push, a merge — is registered by no switch at \
                     all, because acceptance is a human act"
                }
                true => {
                    "and that is every tool it has. A tool that lands a change — a commit, a \
                     push, a merge — is registered by no switch, because acceptance is a human \
                     act: this server writes into a working tree that a person reviews and \
                     commits"
                }
            };
            Failure {
                code: -32602,
                message: format!(
                    "`{name}` is not a tool this server registers. It registers {}, {why}",
                    names.join(", ")
                ),
            }
        })
        .copied()?;
    // Every declared argument, read in the shape the tool declares for it. A
    // required one that is absent is a refusal naming it, and a repeatable one
    // that arrived as a bare string is a refusal naming the shape.
    let mut given: Vec<(&'static str, String)> = Vec::new();
    let mut listed: Vec<(&'static str, Vec<String>)> = Vec::new();
    for argument in tool.arguments {
        match argument.repeatable {
            false => match arguments.and_then(|map| scalar(map, argument.name)) {
                Some(value) => given.push((argument.name, value)),
                None if argument.required => {
                    return Err(Failure {
                        code: -32602,
                        message: format!(
                            "`{}` takes `{}`, and none was given",
                            tool.name, argument.name
                        ),
                    })
                }
                None => {}
            },
            true => listed.push((argument.name, repeated(arguments, tool.name, argument)?)),
        }
    }
    let held = |name: &str| -> String {
        given
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    let repeated_held = |name: &str| -> Vec<String> {
        listed
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, values)| values.clone())
            .unwrap_or_default()
    };

    if tool.writes {
        return write(server, tool, &held, &repeated_held);
    }
    let argument = tool
        .arguments
        .first()
        .map(|argument| held(argument.name))
        .unwrap_or_default();

    // The machine contract of `route` and `governing_docs_for_path` (#1248).
    // The text block is for a person and is not a parse target: a path may hold
    // ` (`, and a summary may hold any word an evidence line starts with.
    let mut structured: Option<Json> = None;
    let text = match tool.name {
        "route" => {
            // The tool holds no tree, but it reads a link inside the root as
            // the verb does, so the two name one document for one edit (#1433).
            let real = |path: &str| headwater_census::walk::real_within(server.root, path);
            let mut route = surface.route_through(
                &argument,
                Budget::default(),
                &|_| crate::Entry::Absent,
                &real,
            );
            // The verb's filter, on the verb's terms: git is read only where
            // the route named an ungoverned path (#953, #1161).
            if !route.ungoverned.is_empty() {
                route.retain_unignored(&(server.ignored)());
            }
            // Taken after the filter, so the structured answer and the text
            // name the same paths. It is the `route --json` document without
            // its `text` member, which is folded for a terminal: the text
            // block below carries the report once, unfolded.
            structured = Some(crate::json::route_structured(&route));
            // Never folded: a fold hangs a continuation at the indent of an
            // evidence line.
            route.render_at(headwater_check::paint::ColorMode::Plain, None)
        }
        // A path argument is read the way `headwater explain` reads one, through
        // the same `typed`, so each path tool and the verb find one document for
        // one spelling, and refuse a path that leaves the repository in the
        // verb's own sentence (#1227, #1249).
        // A code file is answered as the verb answers it, through the same two
        // functions of `explain.rs` and in the verb's order (#2063).
        "explain" => match retried(
            server,
            &argument,
            |target| surface.answer(server.root, target, true),
            |found| found.path(),
        )
        .or_else(|| governed(server, surface, &argument))
        {
            // Plain, unconditionally: an MCP server's own stdout is never a
            // terminal, so a real invocation piped the same way would sense
            // the same mode.
            // A row the walk could not read answers with the verb's refusal
            // and never as a document (#1366).
            Some(Explained::Document(explanation)) => match explanation.refusal() {
                Some(refusal) => format!("{refusal}\n"),
                None => explanation.render(headwater_check::paint::ColorMode::Plain),
            },
            Some(Explained::Governed(governed)) => {
                governed.render(headwater_check::paint::ColorMode::Plain)
            }
            None => missing(server, &argument),
        },
        "related" => match retried(
            server,
            &argument,
            |target| surface.find(target),
            |found| found.path,
        ) {
            Some(document) => {
                let mut out = String::new();
                for neighbour in surface.related(&document) {
                    out.push_str(&neighbour.render());
                    out.push('\n');
                }
                match out.is_empty() {
                    true => format!("{argument} declares no relation, and none names it\n"),
                    false => out,
                }
            }
            // A row the walk could not read is not a document, and it is
            // refused in the sentence `explain` refuses it in, with this
            // tool's name as the verb (#1366).
            None => match retried(
                server,
                &argument,
                |target| surface.explain(target),
                |found| found.path.as_str(),
            )
            .and_then(|explanation| explanation.refusal_for("related"))
            {
                Some(refusal) => format!("{refusal}\n"),
                None => missing(server, &argument),
            },
        },
        "resolve_identifier" => match surface.resolve_identifier(&argument) {
            Resolved::Document(pointer) => format!("{}\n", pointer.render()),
            Resolved::NearMiss(path) => {
                format!("no typed document carries {argument}; {path} carries it, untyped\n")
            }
            Resolved::Nothing => format!("no document carries {argument}\n"),
        },
        // The argument is a code path and not a document, so it is always
        // read through `within` rather than retried: `./src/x.rs` is
        // `src/x.rs`, and a path outside the repository is refused in the
        // verb's sentence rather than answered as governed by nothing (#1249).
        // The refusal keeps `pointers`, empty, so the machine contract of
        // #1248 never loses its member.
        "governing_docs_for_path" => {
            let reached =
                headwater_census::walk::within(server.root, server.corpus_roots, &argument);
            // A path that reaches its file through a link inside the root is
            // answered for that file as well, as the verb answers it (#1433).
            // `within` stays lexical, so the refusal of #1249 is unchanged.
            let governing = match &reached {
                Some(relative) => surface.governing_docs_reached(server.root, relative),
                None => Vec::new(),
            };
            structured = Some(crate::json::pointers_value(&governing));
            match governing.is_empty() {
                true if reached.is_none() => format!("{}\n", crate::outside_text(&argument)),
                true => format!("no document governs {argument}\n"),
                false => {
                    let mut out = String::new();
                    for pointer in &governing {
                        out.push_str(&pointer.render());
                        out.push('\n');
                    }
                    out
                }
            }
        }
        "check" => fresh_check(server, stamp, &argument)?,
        // The taxonomy alone, through the one renderer the verb calls, so the
        // tool and `headwater taxonomy kinds` answer the same bytes (#1580).
        "kinds" => {
            let kinds = crate::kinds::Kinds::of(
                server.package,
                server.version,
                server.declared.shape,
                server.declared.taxonomy,
            );
            let text = match argument.as_str() {
                "text" => kinds.text(),
                "json" => kinds.json().render_pretty(),
                _ => {
                    return Err(Failure {
                        code: -32602,
                        message: "`kinds` takes a format, one of text, json".to_string(),
                    })
                }
            };
            structured = Some(kinds.json());
            text
        }
        // Unreachable: `tool` came out of `registered`. Answered rather than
        // panicked, because a panic inside a server is a dropped connection and
        // this is a sentence.
        other => format!("`{other}` is registered and not implemented\n"),
    };

    let mut result = blocks(&[text], true);
    if let (Some(structured), Json::Object(members)) = (structured, &mut result) {
        members.push(("structuredContent".to_string(), structured));
    }
    Ok(Answer {
        tool: tool.name,
        result,
        // A read moves no byte. That is the property `registered` carries for
        // the query class, and this is the line that spends nothing.
        landed: false,
        writes: false,
    })
}

/// The document a path tool's argument names, read the way `headwater
/// explain` reads one (#1227, #1249). The argument as written is tried first,
/// so an identifier and a bare path answer as they always did. On a miss it is
/// read through [`headwater_census::walk::typed`], and a spelling that reads
/// differently is tried again. A retried spelling is a path, so only an
/// answer about that path is taken, and `./<identifier>` never finds the
/// identifier. `explain` and `related` both call this, so the two tools cannot
/// read one spelling two ways.
fn retried<T>(
    server: &Server<'_>,
    argument: &str,
    lookup: impl Fn(&str) -> Option<T>,
    path: impl Fn(&T) -> &str,
) -> Option<T> {
    lookup(argument).or_else(|| {
        headwater_census::walk::typed(server.root, argument)
            .filter(|relative| relative != argument)
            .and_then(|relative| lookup(&relative).filter(|found| path(found) == relative))
    })
}

/// The code-file answer of `explain` for an argument [`retried`] found nothing
/// for. A target shaped like an identifier is not read as a path, as in the
/// verb, so a file of that name needs a spelling such as `./<name>`.
fn governed(server: &Server<'_>, surface: &Surface<'_>, argument: &str) -> Option<Explained> {
    if server.declared.shape.identifier_shaped(argument) {
        return None;
    }
    let relative = headwater_census::walk::within(server.root, server.corpus_roots, argument)?;
    surface
        .explain_code(server.root, &relative)
        .map(Explained::Governed)
}

/// The refusal a path tool answers when [`retried`] found nothing, and for
/// `explain` when [`governed`] found nothing either: the one outside sentence
/// where the path leaves the repository, through a symlink too
/// ([`headwater_census::walk::within`]), and "not a document" where it stays
/// inside.
fn missing(server: &Server<'_>, argument: &str) -> String {
    match headwater_census::walk::within(server.root, server.corpus_roots, argument) {
        None => format!("{}\n", crate::outside_text(argument)),
        Some(_) => format!("{argument} is not a document of this corpus\n"),
    }
}

/// The command that runs this engine from the repository root: the server's
/// own executable, relative to the root where it lies under it (#1880, round
/// 2). A session whose `PATH` holds no `headwater` can still run the verb a
/// sentence of this server names.
fn command(server: &Server<'_>) -> String {
    let Ok(exe) = std::env::current_exe() else {
        return "headwater".to_string();
    };
    let root = std::fs::canonicalize(server.root).unwrap_or_else(|_| server.root.to_path_buf());
    match exe.strip_prefix(&root) {
        Ok(relative) => format!("./{}", relative.display()),
        Err(_) => exe.display().to_string(),
    }
}

/// `check` over the tree as it is now (#1880, round 2): the server's own
/// binary, run as `headwater check --no-cache`, so the run walks the current
/// tree and writes nothing. For `text` and `json` the answer is the totals,
/// every finding on a file changed since the walk this server holds or naming one,
/// and a count by rule for the rest. `sarif` and `markdown` are the run's own
/// bytes.
fn fresh_check(server: &Server<'_>, stamp: &stale::Stamp, format: &str) -> Result<String, Failure> {
    if Format::parse(format).is_none() {
        let names: Vec<&str> = Format::ALL.iter().map(|format| format.name()).collect();
        return Err(Failure {
            code: -32602,
            message: format!("`check` takes a format, one of {}", names.join(", ")),
        });
    }
    let cmd = command(server);
    let machine = format == "text" || format == "json";
    let wanted = if machine { "json" } else { format };
    // The date the server fixed when it started, and not the host's date:
    // AI integration (docs/spec/ai-integration.md) fixes the clock for the life of the server (#1880, PR #1943).
    let now = server.now.now().render();
    let stdout = match server.rerun {
        Rerun::InProcess => check(server, wanted)?,
        Rerun::Executable => {
            let exe = std::env::current_exe().map_err(|error| Failure {
                code: -32603,
                message: format!(
                    "this server cannot name its own executable to run the check: {error}"
                ),
            })?;
            let output = std::process::Command::new(exe)
                .args([
                    "check",
                    "--no-cache",
                    "--format",
                    wanted,
                    "--now",
                    &now,
                    "--root",
                ])
                .arg(server.root)
                .output()
                .map_err(|error| Failure {
                    code: -32603,
                    message: format!("`{cmd} check` did not start: {error}"),
                })?;
            let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
            if stdout.trim().is_empty() {
                return Ok(format!(
                    "`{cmd} check --no-cache` over the tree as it is now refused, and wrote:\n{}",
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
            stdout
        }
    };
    if !machine {
        return Ok(stdout);
    }
    let Some(findings) = headwater_yaml::load(&stdout).ok().and_then(|parsed| {
        let map = parsed.value.as_map()?;
        let list = map.get("findings")?.value.as_seq()?;
        Some(
            list.iter()
                .filter_map(|node| node.value.as_map())
                .map(|finding| {
                    let field = |key: &str| scalar(finding, key).unwrap_or_default();
                    [
                        field("rule"),
                        field("severity"),
                        field("path"),
                        field("line"),
                        field("column"),
                        field("message"),
                        field("remediation"),
                    ]
                })
                .collect::<Vec<[String; 7]>>(),
        )
    }) else {
        return Ok(stdout);
    };
    let changed = stamp.since(server.root);
    let mine = |finding: &[String; 7]| {
        changed
            .iter()
            .any(|path| finding[2] == *path || finding[5].contains(path.as_str()))
    };
    let count = |severity: &str| findings.iter().filter(|f| f[1] == severity).count();
    let (errors, warns, infos) = (count("error"), count("warn"), count("info"));
    let ours: Vec<&[String; 7]> = findings.iter().filter(|f| mine(f)).take(200).collect();
    let mut others: Vec<(String, String, usize)> = Vec::new();
    for finding in findings.iter().filter(|f| !mine(f)) {
        match others
            .iter_mut()
            .find(|(rule, severity, _)| *rule == finding[0] && *severity == finding[1])
        {
            Some(entry) => entry.2 += 1,
            None => others.push((finding[0].clone(), finding[1].clone(), 1)),
        }
    }
    others.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    if format == "json" {
        let finding_json = |f: &[String; 7]| {
            Json::Object(vec![
                ("rule".to_string(), Json::string(f[0].clone())),
                ("severity".to_string(), Json::string(f[1].clone())),
                ("path".to_string(), Json::string(f[2].clone())),
                (
                    "line".to_string(),
                    Json::Raw(if f[3].is_empty() {
                        "null".to_string()
                    } else {
                        f[3].clone()
                    }),
                ),
                (
                    "column".to_string(),
                    Json::Raw(if f[4].is_empty() {
                        "null".to_string()
                    } else {
                        f[4].clone()
                    }),
                ),
                ("message".to_string(), Json::string(f[5].clone())),
                ("remediation".to_string(), Json::string(f[6].clone())),
            ])
        };
        return Ok(Json::Object(vec![
            ("walked".to_string(), Json::string("the tree as it is now")),
            ("now".to_string(), Json::string(now.clone())),
            (
                "totals".to_string(),
                Json::Object(vec![
                    (
                        "findings".to_string(),
                        Json::Raw(findings.len().to_string()),
                    ),
                    ("error".to_string(), Json::Raw(errors.to_string())),
                    ("warn".to_string(), Json::Raw(warns.to_string())),
                    ("info".to_string(), Json::Raw(infos.to_string())),
                ]),
            ),
            (
                "changed_since_start".to_string(),
                Json::Array(
                    changed
                        .iter()
                        .map(|path| Json::string(path.clone()))
                        .collect(),
                ),
            ),
            (
                "findings_on_changed_files".to_string(),
                Json::Array(ours.iter().map(|f| finding_json(f)).collect()),
            ),
            (
                "other_findings_by_rule".to_string(),
                Json::Array(
                    others
                        .iter()
                        .map(|(rule, severity, n)| {
                            Json::Object(vec![
                                ("rule".to_string(), Json::string(rule.clone())),
                                ("severity".to_string(), Json::string(severity.clone())),
                                ("count".to_string(), Json::Raw(n.to_string())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
        .render_pretty());
    }
    let mut out = format!(
        "This is a run of `{cmd} check --no-cache` over the tree as it is now, not over the walk \
         this server holds.\nThe date is {now}, fixed when this server started.\n{} \
         findings: {errors} error, {warns} warn, {infos} info.\n\n",
        findings.len()
    );
    match changed.is_empty() {
        true => out.push_str("No file has changed since the walk this server holds.\n"),
        false => {
            out.push_str(&format!(
                "Every finding on the {} file(s) changed since the walk this server holds, or that names \
                 one of them ({}):\n",
                changed.len(),
                ours.len()
            ));
            for f in &ours {
                out.push_str(&format!(
                    "  {}:{}:{} {}\n    {}: {}\n",
                    f[2], f[3], f[4], f[1], f[0], f[5]
                ));
                if !f[6].is_empty() {
                    out.push_str(&format!("    fix: {}\n", f[6]));
                }
            }
            if ours.is_empty() {
                out.push_str("  none\n");
            }
        }
    }
    out.push_str(
        "\nThe other findings, counted by rule. None of them is on a file changed since this \
         server started:\n",
    );
    for (rule, severity, n) in &others {
        out.push_str(&format!("  {n} {severity} {rule}\n"));
    }
    out.push_str(&format!(
        "For every finding in full, run `{cmd} check --no-cache` from the repository root.\n"
    ));
    Ok(out)
}

/// One or two content blocks, in the shape a tool result takes.
fn blocks(texts: &[String], ok: bool) -> Json {
    Json::object([
        (
            "content",
            Json::Array(
                texts
                    .iter()
                    .filter(|text| !text.is_empty())
                    .map(|text| {
                        Json::object([
                            ("type", Json::string("text")),
                            ("text", Json::string(text.clone())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("isError", Json::Bool(!ok)),
    ])
}

/// A repeatable argument, which arrives as a list of strings or not at all.
fn repeated(
    arguments: Option<&Mapping>,
    tool: &str,
    argument: &Argument,
) -> Result<Vec<String>, Failure> {
    let Some(node) = arguments.and_then(|map| map.get(argument.name)) else {
        return Ok(Vec::new());
    };
    let refuse = || Failure {
        code: -32602,
        message: format!(
            "`{tool}` takes `{}` as a list of strings, and one arrived in another shape. Write \
             `[\"{}\"]` rather than a bare string",
            argument.name,
            match argument.name {
                "relates" => "supersedes=HW-DR-0007",
                other => other,
            }
        ),
    };
    let items = node.value.as_seq().ok_or_else(refuse)?;
    items
        .iter()
        .map(|item| {
            item.value
                .as_scalar()
                .map(|scalar| scalar.text.clone())
                .ok_or_else(refuse)
        })
        .collect()
}

/// One call of the working-tree write class.
///
/// Both arms are the verb the caller supplied, run whole. Nothing about a run
/// is decided here: this function reads the arguments the tool declared, hands
/// them over, and turns the two streams that come back into two content blocks.
fn write(
    server: &Server<'_>,
    tool: &'static Tool,
    held: &dyn Fn(&str) -> String,
    listed: &dyn Fn(&str) -> Vec<String>,
) -> Result<Answer, Failure> {
    // Unreachable: `registered` lists the write class only where this is
    // `Some`, and the tool came out of `registered`. Answered rather than
    // unwrapped, for the reason the arm above is answered.
    let Some(writing) = &server.writing else {
        return Err(Failure {
            code: -32603,
            message: format!("`{}` is registered and this server cannot write", tool.name),
        });
    };

    let written = match tool.name {
        "new" => {
            let mut relates = Vec::new();
            for pair in listed("relates") {
                // The form is the CLI's form, and a value that is not in it is
                // refused rather than guessed at. A relation name with no
                // target is an edge to nothing.
                let Some((relation, target)) = pair.split_once('=') else {
                    return Err(Failure {
                        code: -32602,
                        message: format!(
                            "`{pair}` is not `<relation>=<identifier>`, which is the form \
                             `relates` takes"
                        ),
                    });
                };
                relates.push((relation.to_string(), target.to_string()));
            }
            (writing.scaffold)(&held("kind"), &held("title"), &relates).map_err(|why| Failure {
                // Every refusal of the scaffolder is about the request: an
                // unknown kind, an end a relation forbids, a target that
                // resolves to nothing, a document that already exists. It
                // decides everything before it writes anything, so a refusal
                // wrote nothing.
                code: -32602,
                message: format!("nothing was written. {why}"),
            })?
        }
        "fix" => {
            let named = held("format");
            let Some(format) = Format::parse(&named) else {
                let names: Vec<&str> = Format::ALL.iter().map(|format| format.name()).collect();
                return Err(Failure {
                    code: -32602,
                    message: format!("`fix` takes a format, one of {}", names.join(", ")),
                });
            };
            (writing.fix)(format).map_err(|why| Failure {
                // A refusal here is a file this engine would not write, which
                // is a fact about the tree rather than about the request.
                code: -32000,
                message: why,
            })?
        }
        other => {
            return Err(Failure {
                code: -32603,
                message: format!("`{other}` is registered and not implemented"),
            })
        }
    };

    Ok(Answer {
        tool: tool.name,
        result: blocks(&[written.account, written.artifact], written.ok),
        landed: written.landed,
        writes: true,
    })
}

/// One run of the check layer, in the format the caller named.
///
/// The three inputs the module comment settles are all read off [`Server`]
/// rather than decided here, and the fourth is this function's argument. What
/// is left is the call the CLI makes with the same five values, so the bytes
/// are the CLI's bytes.
fn check(server: &Server<'_>, format: &str) -> Result<String, Failure> {
    let Some(format) = Format::parse(format) else {
        let names: Vec<&str> = Format::ALL.iter().map(|format| format.name()).collect();
        return Err(Failure {
            code: -32602,
            // The same list the CLI refuses an unknown `--format` with, because
            // a caller told two different things about one closed set has to
            // find out which one is current.
            message: format!("`check` takes a format, one of {}", names.join(", ")),
        });
    };
    // No cache, and the run is therefore complete every time. See the module
    // comment: one rule for the whole server, and the check layer's (docs/spec/check-layer.md) invariant is what
    // makes it cost time rather than an answer.
    let mut cache = Cache::disabled();
    let run = headwater_check::run(
        server.census,
        server.graph,
        &server.declared,
        server.claims,
        &server.now,
        &mut cache,
    );
    let artifact = headwater_adapter::render(
        &run,
        server.census,
        server.graph,
        &server.subject(&server.now.now().render()),
        format,
    );
    // The audit the CLI fails a run on, which a caller here is less able to
    // perform for itself: it holds one artifact rather than a terminal, and a
    // finding that reached no output is invisible to it. A defective adapter is
    // an engine defect rather than a fact about the corpus, so it reaches the
    // protocol as an internal error and never as a report with a hole in it.
    let audited = headwater_adapter::census_at(&run, format, &artifact, false);
    match audited.is_defective() {
        false => Ok(artifact),
        true => Err(Failure {
            code: -32603,
            message: audited.complaint(format),
        }),
    }
}

/// A scalar member of a mapping, as text.
fn scalar(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// A value echoed back in the JSON type it arrived in.
///
/// A request identifier is a number or a string, and a response has to carry
/// back the one the client sent. The loader gives the text and the style it was
/// written in, and a plain scalar that reads as an integer is the number case.
fn raw(value: &Value) -> String {
    let Some(scalar) = value.as_scalar() else {
        return "null".to_string();
    };
    match headwater_yaml::core_schema::as_int(scalar).is_some() {
        true => scalar.text.clone(),
        false => Json::string(scalar.text.clone()).render(),
    }
}

/// The stdio loop: one JSON object per line, in and out.
///
/// It answers until standard input closes. A line that is not a message is
/// skipped rather than answered, because a response to an unparsed message
/// carries no identifier that any client could match it to.
///
/// The session outlives no loop: a server that wrote keeps answering the
/// refusal until the client closes the pipe, rather than exiting under a client
/// that is still talking to it.
///
/// A response that cannot be written ends the loop with the error, and the
/// caller decides the status. It used to end the loop silently, and `mcp` then
/// exited 0 under a client that never received an answer
/// ([#1157](https://github.com/headwater-ai/headwater/issues/1157)). Input that
/// cannot be read ends it as a closed input does.
pub fn serve(
    mut session: Session<'_>,
    input: impl std::io::BufRead,
    output: impl std::io::Write,
) -> std::io::Result<()> {
    exchange(input, output, |line| respond(&mut session, line))
}

/// Serve a directory that holds no corpus: the handshake, an empty list of
/// tools, and a refusal of each call.
///
/// The server of an agent plugin starts in every repository of a person.
/// Claude Code keeps the failure of such a server for some minutes and then
/// gives no tool in the next repository, so this server does not fail (#2576).
pub fn serve_no_tool(
    input: impl std::io::BufRead,
    output: impl std::io::Write,
) -> std::io::Result<()> {
    exchange(input, output, |line| {
        replied(line, |method, _| match method {
            "tools/list" => Some(Ok(Json::object([("tools", Json::Array(Vec::new()))]))),
            "tools/call" => Some(Err(Failure {
                code: -32000,
                message: "this directory has no `.headwater/taxonomy.yml`, so this server has no \
                          tool"
                    .to_string(),
            })),
            _ => None,
        })
    })
}

/// Answer each line of `input` on `output`, until the client closes it.
fn exchange(
    input: impl std::io::BufRead,
    mut output: impl std::io::Write,
    mut answer: impl FnMut(&str) -> Option<String>,
) -> std::io::Result<()> {
    for line in input.lines() {
        let Ok(line) = line else { return Ok(()) };
        if line.trim().is_empty() {
            continue;
        }
        let Some(response) = answer(&line) else {
            continue;
        };
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(())
}
