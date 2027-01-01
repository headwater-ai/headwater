// SPDX-License-Identifier: Apache-2.0
//! The MCP surface, over the same fixture tree the reads are recorded on.
//!
//! The recorded file is `fixtures/query.mcp`: a session, request by response.
//! Everything a recording cannot carry is asserted instead — that a server with
//! no switch registers no tool that writes, that the landed-write class reaches
//! no handler under any switch, that the `check` tool answers the bytes the CLI
//! answers over the same corpus at the same date, and that a call which moved a
//! byte ends the session.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-query --test main mcp::
//!
//! # The write class is a pair of functions here, as it is in the CLI
//!
//! [`headwater_query::mcp::Writing`] holds the two verbs rather than the parts
//! of them, so this suite states what a verb did rather than running a
//! scaffolder. That is the point of the shape: a test can hand the server a
//! verb that writes a stated file and a verb that writes nothing, and then
//! assert the one rule the server itself owns — that the seal follows the bytes
//! and never the call.

use headwater_adapter::{Format, Subject};
use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::register::Register;
use headwater_check::{Cache, Context, Date, Declared, Shape};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::mcp::{
    self, Rerun, Server, Session, Walk, Watched, Writing, Written, QUERY_CLASS, WRITE_CLASS,
};
use headwater_query::Surface;
use headwater_yaml::{Spanned, Value};
use std::path::{Path, PathBuf};

/// The one corpus root of the fixture tree, which a server borrows for as long
/// as it runs.
static QUERY_ROOTS: std::sync::LazyLock<[String; 1]> =
    std::sync::LazyLock::new(|| ["query".to_string()]);

/// The date the recorded session is answered at.
///
/// Stated rather than read, because the report a `check` call returns names the
/// date it evaluated against and a recording of it would otherwise change every
/// midnight.
///
/// The value is inside one document's participation window and past another's,
/// which is what [`LATER`] is chosen against.
const RECORDED_AT: &str = "2026-03-15";

/// A date after every participation window of the fixture tree has elapsed.
///
/// A server holds the clock it started with, so two servers over one corpus
/// differ in what they report and in what they find. This is the second of the
/// two, and the finding count between them is the difference.
const LATER: &str = "2027-03-01";

/// The lock digest this fixture answers under.
///
/// The fixture taxonomy is not a resolved package, so no lock file states one.
/// The value is still an input to every report, so it is a constant here rather
/// than an empty string that a reader would take for a missing field.
const LOCK: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// One session, in the order a client opens one.
const SESSION: [&str; 10] = [
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    r#"{"jsonrpc":"2.0","id":"3","method":"tools/call","params":{"name":"route","arguments":{"task":"why is throttling applied at the edge"}}}"#,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"resolve_identifier","arguments":{"id":"DR-FIX-0031"}}}"#,
    r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"related","arguments":{"target":"query/specs/api-design.md"}}}"#,
    r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"check","arguments":{"format":"markdown"}}}"#,
    // A format nobody declared. The refusal names the closed set, which is the
    // list `check --format` names when a terminal asks the same wrong question.
    r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"check","arguments":{"format":"yaml"}}}"#,
    r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"new","arguments":{"kind":"decision"}}}"#,
    r#"{"jsonrpc":"2.0","id":9,"method":"resources/read","params":{"uri":"file:///etc/passwd"}}"#,
];

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

struct Built {
    /// The root the fixture corpus was read from, which the server reads a
    /// path argument against.
    root: PathBuf,
    census: Census,
    /// No store under the fixture tree, so this is empty. The server takes one
    /// as a check run does, and empty is a real answer rather than a stand-in.
    claims: headwater_check::claim::Claims,
    graph: Graph,
    shape: Shape,
    taxonomy: Taxonomy,
    relations: Declarations,
    register: Register,
    /// No snapshot under the fixture tree, so this is empty, on the same
    /// terms as `claims` above.
    observations: headwater_check::Observations,
    config: Config,
    /// The exclusions the census walked under, which the stale detector
    /// skips. None for the checked-in tree.
    exclusions: Vec<(String, String)>,
    /// What the walk read beside the corpus root: the fixture taxonomy.
    beside: Vec<String>,
    /// The lock digest every report states: [`LOCK`] for the checked-in tree,
    /// and the digest of the taxonomy for a tree a case reloads.
    lock: String,
}

fn fixture_tree() -> Built {
    fixture_tree_at(&fixtures_dir())
}

/// The fixture corpus read from `at`, which is the checked-in tree for every
/// case but one. `a_session_writes_nothing_to_the_corpus_it_reads` passes a
/// private copy, because the bless run of
/// `the_session_runs_to_the_recorded_transcript` rewrites `query.mcp` in the
/// checked-in tree while that case's snapshot is open (#1038).
fn fixture_tree_at(at: &Path) -> Built {
    Built {
        lock: LOCK.to_string(),
        ..loaded_from(at, &[]).expect("the fixture tree loads")
    }
}

/// The fixture corpus read from `at` under `exclusions`, or the sentence that
/// says why it did not load: the load a reloading server takes (#2195).
///
/// The lock is the digest of the fixture taxonomy's bytes, so a case that
/// edits the taxonomy sees the lock move as a resolved repository would.
fn loaded_from(at: &Path, exclusions: &[(String, String)]) -> Result<Built, String> {
    let corpus = Corpus::declared(at, &*QUERY_ROOTS, exclusions);
    let source = std::fs::read_to_string(at.join("query.taxonomy.yml"))
        .map_err(|error| format!("the fixture taxonomy did not read: {error}"))?;
    let root = headwater_yaml::load(&source)
        .map_err(|error| format!("the fixture taxonomy is not YAML: {error:?}"))?
        .value
        .as_map()
        .ok_or("the fixture taxonomy is not a mapping")?
        .clone();
    let refused = |what: &str| format!("the fixture taxonomy's {what} did not read");
    let taxonomy = Taxonomy::read(&root).map_err(|_| refused("shelves"))?;
    let relations = Declarations::read(&root).map_err(|_| refused("relations"))?;
    let shape = Shape::read(&root).map_err(|_| refused("shape"))?;
    let register = Register::read(&root).map_err(|_| refused("register"))?;
    let census = census::take(&corpus, &taxonomy);
    let graph = Graph::build(
        &census,
        &relations,
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    );
    Ok(Built {
        root: at.to_path_buf(),
        census,
        claims: headwater_check::claim::Claims::at(at),
        graph,
        shape,
        taxonomy,
        relations,
        register,
        observations: headwater_check::Observations::empty(),
        config: Config::default(),
        exclusions: exclusions.to_vec(),
        beside: vec!["query.taxonomy.yml".to_string()],
        lock: headwater_hash::digest(source.as_bytes()),
    })
}

impl Built {
    fn surface(&self) -> Surface<'_> {
        Surface::over(
            &self.census,
            &self.graph,
            &self.shape,
            &self.taxonomy,
            &self.relations,
            &self.config,
        )
    }

    fn declared(&self) -> Declared<'_> {
        Declared {
            lock: &self.lock,
            taxonomy: &self.taxonomy,
            shape: &self.shape,
            relations: &self.relations,
            config: &self.config,
            register: &self.register,
            observations: &self.observations,
            pin: None,
            lock_stale: None,
            agent_budgets: &[],
            scope_coverage: None,
            harvests: &[],
            imports: &[],
            adoption: None,
            source: "query.taxonomy.yml",
        }
    }

    /// A server at a stated date, which is the only way one is built here: the
    /// clock is fixed before a message arrives, and a test that read the system
    /// clock would record a different report every day.
    ///
    /// The write class is off, which is the default shape and the one the
    /// recorded session runs over.
    fn server(&self, at: &str) -> Server<'_> {
        Server {
            surface: self.surface(),
            census: &self.census,
            graph: &self.graph,
            root: &self.root,
            corpus_roots: &*QUERY_ROOTS,
            declared: self.declared(),
            claims: &self.claims,
            // The fixture tree is read as one git ignores nothing under, so
            // the recorded sessions name what they named before #1161.
            ignored: &headwater_graph::scope::Ignored::default,
            package: "query-fixture",
            version: "0.0.0",
            now: Context::at(Date::parse(at).expect("a date")),
            writing: None,
            // A test binary is not `headwater`, so the `check` tool runs the
            // check layer in this process rather than its own executable.
            rerun: Rerun::InProcess,
            watched: Watched {
                exclusions: &self.exclusions,
                beside: &self.beside,
            },
        }
    }

    /// The same server with the working-tree write class registered, over the
    /// two verbs a caller supplied.
    fn writing<'a>(&'a self, at: &str, writing: Writing<'a>) -> Server<'a> {
        Server {
            writing: Some(writing),
            ..self.server(at)
        }
    }
}

/// The two verbs of the write class, as a caller supplies them.
struct Verbs {
    #[allow(clippy::type_complexity)]
    scaffold: Box<dyn Fn(&str, &str, &[(String, String)]) -> Result<Written, String>>,
    fix: Box<dyn Fn(Format) -> Result<Written, String>>,
}

impl Verbs {
    fn writing(&self) -> Writing<'_> {
        Writing {
            scaffold: &*self.scaffold,
            fix: &*self.fix,
        }
    }
}

/// A `Writing` whose two verbs state what they did rather than doing it.
///
/// The server owns one rule about a write and it is the seal, so what the
/// suite needs is control over the one fact the seal reads.
fn verbs(landed: bool) -> Verbs {
    let scaffold = move |kind: &str, title: &str, relates: &[(String, String)]| {
        Ok(Written {
            account: String::new(),
            artifact: format!(
                "wrote a {kind} called {title}, with {} edge(s)\n",
                relates.len()
            ),
            landed,
            ok: true,
        })
    };
    let fix = move |format: Format| {
        Ok(Written {
            account: match landed {
                true => "headwater: fixed one file (1 patch)\n".to_string(),
                false => "headwater: no finding of this run carries a patch\n".to_string(),
            },
            artifact: format!("the report, in {}\n", format.name()),
            landed,
            ok: true,
        })
    };
    Verbs {
        scaffold: Box::new(scaffold),
        fix: Box::new(fix),
    }
}

/// A loader that hands back the server a case built, every time it is asked.
///
/// The checked-in fixture tree does not move under a case, so a second walk of
/// it is the walk the case already holds. A case that edits a tree builds a
/// loader that walks a private copy again, as `headwater mcp` does.
fn over<'s>(server: &'s Server<'s>) -> impl Fn() -> Result<Box<dyn Walk + 's>, String> + 's {
    move || Ok(Box::new(server))
}

/// A session over the server a case built, whose every walk is that server.
fn opened<'s>(server: &'s Server<'s>) -> Session<'s> {
    Session::open(server.root, Box::new(over(server)), over(server)).expect("it loads")
}

fn session(server: &Server<'_>) -> String {
    let mut held = opened(server);
    let mut out = String::new();
    for request in SESSION {
        out.push_str("→ ");
        out.push_str(request);
        out.push('\n');
        match mcp::respond(&mut held, request) {
            Some(response) => {
                out.push_str("← ");
                out.push_str(&response);
                out.push('\n');
            }
            None => out.push_str("← (a notification takes no response)\n"),
        }
    }
    out
}

/// One request, answered by a session nobody else is holding.
fn once(server: &Server<'_>, request: &str) -> String {
    mcp::respond(&mut opened(server), request).expect("a request takes a response")
}

/// The request that calls one tool with the arguments given.
fn calling(tool: &str, arguments: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
    )
}

/// `text` as a JSON string, quotes included.
///
/// A path on Windows holds a `\` in each separator, and a JSON string holds a
/// `\` only as `\\`. A request that writes the path as it is spelled is not
/// JSON there, and takes no response.
fn string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            character if u32::from(character) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", u32::from(character)));
            }
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

/// Every content block a call returned, out of the JSON-RPC envelope.
///
/// The envelope is JSON, and the text inside it is a report with newlines in
/// it, so this reads the payload back through the loader rather than by cutting
/// the string.
fn content(response: &str) -> Vec<String> {
    headwater_yaml::load(response)
        .expect("a response is JSON")
        .value
        .as_map()
        .expect("an object")
        .get("result")
        .expect("a result rather than an error")
        .value
        .as_map()
        .expect("an object")
        .get("content")
        .expect("content")
        .value
        .as_seq()
        .expect("a list")
        .iter()
        .map(|block| {
            block
                .value
                .as_map()
                .expect("an object")
                .get("text")
                .expect("text")
                .value
                .as_scalar()
                .expect("a scalar")
                .text
                .clone()
        })
        .collect()
}

/// The one block a read answers with.
fn tool_text(response: &str) -> String {
    let blocks = content(response);
    assert_eq!(blocks.len(), 1, "a read answers with one block");
    blocks.into_iter().next().expect("one block")
}

/// The `structuredContent` a call returned, out of the JSON-RPC envelope, or
/// `None` where the result carries no such member.
fn structured(response: &str) -> Option<Spanned<Value>> {
    headwater_yaml::load(response)
        .expect("a response is JSON")
        .value
        .as_map()
        .expect("an object")
        .get("result")
        .expect("a result rather than an error")
        .value
        .as_map()
        .expect("an object")
        .get("structuredContent")
        .cloned()
}

/// The string member `key` of an object node, where the object has one.
fn member(node: &Spanned<Value>, key: &str) -> Option<String> {
    node.value
        .as_map()
        .expect("an object")
        .get(key)
        .and_then(|value| value.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// A value without its spans, so two documents written in two layouts compare
/// on what they say.
fn canonical(value: &Value) -> String {
    match value {
        Value::Scalar(scalar) => format!("{:?}", scalar.text),
        Value::Seq(items) => format!(
            "[{}]",
            items
                .iter()
                .map(|item| canonical(&item.value))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Map(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|entry| format!("{:?}:{}", entry.key.value, canonical(&entry.value.value)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

/// The list member `pointers` of a structured answer.
fn pointers_of(node: &Spanned<Value>) -> Vec<Spanned<Value>> {
    node.value
        .as_map()
        .expect("an object")
        .get("pointers")
        .expect("pointers")
        .value
        .as_seq()
        .expect("a list")
        .to_vec()
}

fn call_check(server: &Server<'_>, format: &str) -> String {
    tool_text(&once(
        server,
        &calling("check", &format!(r#"{{"format":"{format}"}}"#)),
    ))
}

#[test]
fn the_session_runs_to_the_recorded_transcript() {
    let built = fixture_tree();
    let actual = session(&built.server(RECORDED_AT));
    let recorded = fixtures_dir().join("query.mcp");
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(&recorded, &actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(&recorded)
        .unwrap_or_else(|e| panic!("{}: {e}. Run with HEADWATER_BLESS=1", recorded.display()));
    assert_eq!(expected, actual);
}

/// `serverInfo.version` names [`headwater_resolve::release::ENGINE`] and not
/// this crate's own `env!("CARGO_PKG_VERSION")`.
///
/// [`the_session_runs_to_the_recorded_transcript`] would also catch a
/// regression here, but only by accident: it compares the whole transcript
/// byte for byte, so its failure message is a giant diff rather than a
/// statement about a version disagreeing, and `HEADWATER_BLESS=1` absorbs the
/// drift into the golden file with nobody the wiser (#308 shipped exactly
/// this way). This asserts the one field, by name, against the constant.
#[test]
fn serverinfo_version_names_the_engine_constant() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let response = once(&server, SESSION[0]);
    let version = headwater_yaml::load(&response)
        .expect("a response is JSON")
        .value
        .as_map()
        .expect("an object")
        .get("result")
        .expect("a result")
        .value
        .as_map()
        .expect("an object")
        .get("serverInfo")
        .expect("serverInfo")
        .value
        .as_map()
        .expect("an object")
        .get("version")
        .expect("version")
        .value
        .as_scalar()
        .expect("a scalar")
        .text
        .clone();
    assert_eq!(
        version,
        headwater_resolve::release::ENGINE,
        "serverInfo.version names this crate's own env!(\"CARGO_PKG_VERSION\") rather than the \
         constant a `requires_engine` range is read against"
    );
}

/// A server with no switch registers the query class and nothing else.
///
/// This is the whole of the property the write class replaced, held for the
/// default shape. [AI integration](../../../../docs/spec/ai-integration.md) fixes the mechanism: "Where a class of tool is off,
/// the server does not register it, so no handler exists to call." So this
/// asserts the closed list, and then asserts that each write tool [AI integration](../../../../docs/spec/ai-integration.md) names
/// reaches an error that says the server registers no tool that writes.
#[test]
fn no_tool_outside_the_query_class_is_registered_without_the_switch() {
    let names: Vec<&str> = QUERY_CLASS.iter().map(|tool| tool.name).collect();
    assert_eq!(
        names,
        vec![
            "route",
            "explain",
            "related",
            "resolve_identifier",
            "governing_docs_for_path",
            "check",
            "kinds",
            "refresh"
        ]
    );

    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    assert!(mcp::registered(&server).iter().all(|tool| !tool.writes));
    // The working-tree write class of AI integration (docs/spec/ai-integration.md), and the landed write class it
    // refuses outright. `fix` is the one that has to stay refused, because a
    // fix tool is the check tool and a write.
    for tool in ["new", "fix", "commit", "push", "merge"] {
        let response = once(&server, &calling(tool, "{}"));
        assert!(
            response.contains("is not a tool this server registers"),
            "{tool}: {response}"
        );
        assert!(
            response.contains("it registers no tool that writes"),
            "{tool}: {response}"
        );
        // The refusal names the switch, because a client that asked for a write
        // tool is owed the reason rather than a bare no.
        assert!(
            response.contains("headwater mcp --write"),
            "{tool}: {response}"
        );
    }
}

/// The switch registers the working-tree write class and reaches no further.
///
/// [AI integration](../../../../docs/spec/ai-integration.md)'s third row is a refusal rather than a deferral, and no argument of
/// this engine turns it into anything. So a commit, a push and a merge are
/// refused by the server that can write, on a different sentence from the one
/// the server that cannot write gives.
#[test]
fn the_switch_registers_two_tools_and_no_landed_write() {
    let names: Vec<&str> = WRITE_CLASS.iter().map(|tool| tool.name).collect();
    assert_eq!(names, vec!["new", "fix"]);

    let built = fixture_tree();
    let supplied = verbs(false);
    let server = built.writing(RECORDED_AT, supplied.writing());
    let registered: Vec<&str> = mcp::registered(&server)
        .iter()
        .map(|tool| tool.name)
        .collect();
    assert_eq!(
        registered,
        vec![
            "route",
            "explain",
            "related",
            "resolve_identifier",
            "governing_docs_for_path",
            "check",
            "kinds",
            "refresh",
            "new",
            "fix"
        ]
    );
    for tool in ["commit", "push", "merge", "branch", "propose"] {
        let response = once(&server, &calling(tool, "{}"));
        assert!(
            response.contains("is not a tool this server registers"),
            "{tool}: {response}"
        );
        assert!(
            response.contains("acceptance is a human act"),
            "{tool}: {response}"
        );
    }
}

/// A tool that writes says so in the annotation, and a read says the opposite.
///
/// The annotation is not what carries the property, and it is still a fact
/// about the tool. A server that registered a write tool and annotated it
/// `readOnlyHint: true` would be telling a client something false about itself.
#[test]
fn every_tool_annotates_what_it_does() {
    let built = fixture_tree();
    let supplied = verbs(false);
    let server = built.writing(RECORDED_AT, supplied.writing());
    let listed = once(&server, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
    for tool in &QUERY_CLASS {
        assert!(!tool.writes, "{}", tool.name);
    }
    for tool in &WRITE_CLASS {
        assert!(tool.writes, "{}", tool.name);
    }
    // Eight reads and two writes, and the two annotations are the two values.
    assert_eq!(listed.matches(r#""readOnlyHint":true"#).count(), 8);
    assert_eq!(listed.matches(r#""readOnlyHint":false"#).count(), 2);
    assert_eq!(listed.matches(r#""destructiveHint":true"#).count(), 2);
    assert_eq!(listed.matches(r#""destructiveHint":false"#).count(), 8);
}

/// A read answers the same bytes twice, which is what an agent depends on.
#[test]
fn one_request_answers_the_same_bytes_twice() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let mut held = opened(&server);
    for request in SESSION {
        assert_eq!(
            mcp::respond(&mut held, request),
            mcp::respond(&mut held, request),
            "{request}"
        );
    }
}

/// A call that moved a byte ends the walk and not the server, and a call that
/// moved none ends neither (#2195).
///
/// The server walked the corpus before the write, so an answer from that walk
/// after the write would be about a tree that is gone, which HW-OBL-0028
/// measured at two findings over this repository. So the call after a write
/// takes a new walk first and answers from it. The loader here counts its
/// walks, which is how the case sees that the walk was taken again: the first
/// walk is the one the session opened with.
#[test]
fn a_call_that_moved_a_byte_walks_again_before_the_next_call() {
    let built = fixture_tree();
    let walks = std::cell::Cell::new(0);
    let counted = |server: &'_ Server<'_>| {
        walks.set(walks.get() + 1);
        let _ = server;
    };

    // Nothing landed: every later call is answered from the first walk.
    let supplied = verbs(false);
    let quiet = built.writing(RECORDED_AT, supplied.writing());
    let load = || {
        counted(&quiet);
        Ok(Box::new(&quiet) as Box<dyn Walk + '_>)
    };
    let mut held = Session::open(&built.root, Box::new(load), load).expect("it loads");
    for request in [
        calling("fix", r#"{"format":"text"}"#),
        calling("fix", r#"{"format":"text"}"#),
        calling("route", r#"{"task":"throttling"}"#),
    ] {
        let response = mcp::respond(&mut held, &request).expect("a response");
        assert!(!response.contains(r#""error""#), "{request}: {response}");
    }
    assert_eq!(walks.get(), 1, "a call that moved no byte takes no walk");
    drop(held);

    // A byte landed: the writing call is answered in full, and the call after
    // it is answered from a new walk rather than refused.
    walks.set(0);
    let supplied = verbs(true);
    let writing = built.writing(RECORDED_AT, supplied.writing());
    let load = || {
        counted(&writing);
        Ok(Box::new(&writing) as Box<dyn Walk + '_>)
    };
    let mut held = Session::open(&built.root, Box::new(load), load).expect("it loads");
    let first =
        mcp::respond(&mut held, &calling("fix", r#"{"format":"text"}"#)).expect("a response");
    assert!(!first.contains(r#""error""#), "{first}");
    assert!(first.contains("the report, in text"), "{first}");
    assert_eq!(
        walks.get(),
        1,
        "the writing call answers from the verb's own walk"
    );

    for (request, after) in [
        (calling("route", r#"{"task":"throttling"}"#), 2),
        (calling("check", r#"{"format":"text"}"#), 2),
        (calling("resolve_identifier", r#"{"id":"DR-FIX-0031"}"#), 2),
    ] {
        let response = mcp::respond(&mut held, &request).expect("a response");
        assert!(!response.contains(r#""error""#), "{request}: {response}");
        assert!(!response.contains("-32000"), "{request}: {response}");
        assert_eq!(
            walks.get(),
            after,
            "{request}: one new walk after one write"
        );
    }
    // The table is a fact about the registration rather than about the tree.
    let listed = mcp::respond(
        &mut held,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    )
    .expect("a response");
    assert!(!listed.contains(r#""error""#), "{listed}");
}

/// A write tool answers with two content blocks, and the second is the
/// artifact.
///
/// [AI integration](../../../../docs/spec/ai-integration.md) fixes two streams for every verb of this engine. A protocol call has
/// one result, so the account and the artifact arrive as two blocks and keep
/// their separation. A client that read only the last block reads what a
/// terminal reads on standard output.
#[test]
fn a_write_answers_with_the_account_and_then_the_artifact() {
    let built = fixture_tree();
    let supplied = verbs(true);
    let server = built.writing(RECORDED_AT, supplied.writing());
    let response = once(&server, &calling("fix", r#"{"format":"markdown"}"#));
    let blocks = content(&response);
    assert_eq!(
        blocks,
        vec![
            "headwater: fixed one file (1 patch)\n".to_string(),
            "the report, in markdown\n".to_string()
        ]
    );

    // A verb with nothing to say on the account leaves one block, which is what
    // every read answers with.
    let supplied = verbs(false);
    let quiet = built.writing(RECORDED_AT, supplied.writing());
    let response = once(
        &quiet,
        &calling(
            "new",
            r#"{"kind":"decision","title":"A decision","relates":["supersedes=DR-FIX-0031"]}"#,
        ),
    );
    assert_eq!(
        content(&response),
        vec!["wrote a decision called A decision, with 1 edge(s)\n".to_string()]
    );
}

/// `new` takes three arguments, and each one is refused in its own words.
///
/// One string was enough for every read and it is not enough here. A required
/// argument that is absent is named, and a repeatable one that arrived as a
/// bare string is refused with the shape stated rather than read as a single
/// item.
#[test]
fn the_write_tools_take_the_arguments_their_verbs_take() {
    let built = fixture_tree();
    let supplied = verbs(false);
    let server = built.writing(RECORDED_AT, supplied.writing());

    let response = once(&server, &calling("new", r#"{"title":"A decision"}"#));
    assert!(response.contains("`new` takes `kind`"), "{response}");
    let response = once(&server, &calling("new", r#"{"kind":"decision"}"#));
    assert!(response.contains("`new` takes `title`"), "{response}");
    // `relates` is optional, so a call without one runs.
    let response = once(
        &server,
        &calling("new", r#"{"kind":"decision","title":"A decision"}"#),
    );
    assert!(!response.contains(r#""error""#), "{response}");
    assert!(response.contains("with 0 edge(s)"), "{response}");

    let response = once(
        &server,
        &calling(
            "new",
            r#"{"kind":"decision","title":"A decision","relates":"supersedes=DR-FIX-0031"}"#,
        ),
    );
    assert!(response.contains("as a list of strings"), "{response}");
    let response = once(
        &server,
        &calling(
            "new",
            r#"{"kind":"decision","title":"A decision","relates":["supersedes"]}"#,
        ),
    );
    assert!(
        response.contains("is not `<relation>=<identifier>`"),
        "{response}"
    );

    // `fix` takes a format and nothing else: no clock, no root, no path.
    assert_eq!(
        WRITE_CLASS
            .iter()
            .find(|tool| tool.name == "fix")
            .expect("the fix tool")
            .arguments
            .iter()
            .map(|argument| argument.name)
            .collect::<Vec<&str>>(),
        vec!["format"]
    );
    let response = once(&server, &calling("fix", r#"{"format":"yaml"}"#));
    assert!(
        response.contains("`fix` takes a format, one of text, json, sarif, markdown"),
        "{response}"
    );
}

/// The tool answers what the CLI answers in `sarif` and `markdown`, and a
/// summary of the same run in `text` and `json`.
///
/// This is the whole of the "second set of defaults" question, asserted rather
/// than argued. The run on the right is built here from the clock, the
/// declarations, the census and the graph, and rendered through the dispatcher
/// `headwater check` renders through. A tool that reached for a clock of its
/// own, opened a cache, or walked the corpus again would answer something else
/// in at least one format. Since #1880 round 2, `text` and `json` answer the
/// totals and the findings on changed files rather than the verb's bytes, so
/// for those two the test holds the totals of the same run.
#[test]
fn the_check_tool_answers_the_bytes_the_cli_answers() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);

    let mut cache = Cache::disabled();
    let run = headwater_check::run(
        &built.census,
        &built.graph,
        &built.declared(),
        &built.claims,
        &Context::at(Date::parse(RECORDED_AT).expect("a date")),
        &mut cache,
    );
    let subject = Subject {
        package: "query-fixture",
        version: "0.0.0",
        lock: LOCK,
        now: RECORDED_AT,
    };
    for format in Format::ALL {
        let expected =
            headwater_adapter::render(&run, &built.census, &built.graph, &subject, format);
        let answered = call_check(&server, format.name());
        match format.name() {
            "text" => assert!(
                answered.contains(&format!("\n{} findings: ", run.findings.len())),
                "the text format states the totals of the run\n{answered}"
            ),
            "json" => assert!(
                answered.contains(&format!("\"findings\": {},", run.findings.len())),
                "the json format states the totals of the run\n{answered}"
            ),
            _ => assert_eq!(expected, answered, "the {} format", format.name()),
        }
    }
}

/// Every format states the date the server was started at, and no other.
///
/// The clock is fixed once, for the life of the server, and reported in every
/// result. Two servers over one corpus differ in exactly that value, and a tool
/// that read the system clock per call would answer today's date from both.
#[test]
fn the_answer_states_the_date_the_server_fixed() {
    let built = fixture_tree();
    let early = built.server(RECORDED_AT);
    let late = built.server(LATER);
    for format in Format::ALL {
        let from_early = call_check(&early, format.name());
        let from_late = call_check(&late, format.name());
        assert!(
            from_early.contains(RECORDED_AT) && !from_early.contains(LATER),
            "the {} format states no date, or the wrong one",
            format.name()
        );
        assert!(
            from_late.contains(LATER) && !from_late.contains(RECORDED_AT),
            "the {} format states no date, or the wrong one",
            format.name()
        );
        assert_ne!(from_early, from_late, "the {} format", format.name());
    }
}

/// A verdict moves with the clock the server was started at, and not with today.
///
/// The date is not decoration on the report. `relation.participation.overdue`
/// is windowed, so a specification inside its window on one date is past it on
/// a later one, and the two servers below differ in the finding rather than
/// only in the line that states the date. A tool that ignored its server's
/// clock and read the host's would answer the same thing from both.
#[test]
fn a_verdict_moves_with_the_clock_the_server_holds() {
    let built = fixture_tree();
    // One row of the job summary per finding, which is the coarsest grain that
    // counts findings rather than mentions of a rule: the text report names
    // every rule it ran in a list, whether or not the rule found anything.
    let overdue = |at: &str| -> usize {
        call_check(&built.server(at), "markdown")
            .lines()
            .filter(|line| line.contains("`relation.participation.overdue`"))
            .count()
    };
    assert_eq!(
        overdue(RECORDED_AT),
        2,
        "two specifications are past their window at {RECORDED_AT}"
    );
    assert_eq!(
        overdue(LATER),
        3,
        "a third one is past it at {LATER}, and nothing else moved"
    );
}

/// A format nobody declared is refused, and the refusal names the closed set.
///
/// The tool takes no default. A caller that named nothing, or named something
/// outside [the engine architecture](../../../../docs/spec/engine-architecture.md)'s four, gets the list rather than a report in a vocabulary
/// this engine picked for it.
#[test]
fn the_check_tool_takes_a_format_and_defaults_to_none() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    for request in [
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"check","arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"check","arguments":{"format":"yaml"}}}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"check","arguments":{"format":""}}}"#,
    ] {
        let response = once(&server, request);
        assert!(response.contains("error"), "{request}: {response}");
        assert!(
            response.contains("text, json, sarif, markdown") || response.contains("takes `format`"),
            "{request}: {response}"
        );
    }
}

/// [#845](https://github.com/headwater-ai/headwater/issues/845)'s second
/// defect, over the one path a real client reads.
///
/// `tests/reads.rs`'s own match on [`headwater_query::Resolved`] proves what
/// `Surface::resolve_identifier` computes, and it never calls this crate's
/// `mcp::respond` — so it cannot catch a regression in `call`'s own
/// `"resolve_identifier"` render arm, the literal subject of the issue title.
/// This does: `SPEC-FIX-orphan` is the fixture tree's one untyped document
/// carrying an identifier (`fixtures/query/notes/orphan.md`), so this reaches
/// [`Resolved::NearMiss`] through the real wire, and the assertion pins the
/// whole rendered sentence rather than a substring, so a reintroduced repeat
/// of the argument fails it.
#[test]
fn resolve_identifier_over_the_wire_states_the_untyped_path_and_never_repeats_the_argument() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let response = once(
        &server,
        &calling("resolve_identifier", r#"{"id":"SPEC-FIX-orphan"}"#),
    );
    let text = tool_text(&response);
    assert_eq!(
        text,
        "no typed document carries SPEC-FIX-orphan; query/notes/orphan.md carries it, untyped\n"
    );
}

/// [#1227](https://github.com/headwater-ai/headwater/issues/1227): the
/// `explain` tool reads a path the way `headwater explain` does. `./x` and an
/// absolute path under the root the server was started over explain the
/// document `x` names, and a path that leaves the repository is refused as
/// outside it rather than as a document this corpus lacks.
#[test]
fn the_explain_tool_reads_every_spelling_of_a_path_and_refuses_one_outside_the_repository() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let asked = |target: &str| {
        content(&once(
            &server,
            &calling("explain", &format!(r#"{{"target":{}}}"#, string(target))),
        ))
        .concat()
    };
    let document = "query/specs/api-design.md";
    let plain = asked(document);
    assert!(
        plain.contains(document) && !plain.contains("is not a document of this corpus"),
        "the plain path explains the document: {plain}"
    );
    let absolute = built.root.join(document).display().to_string();
    for target in [
        format!("./{document}"),
        format!("query/../{document}"),
        absolute,
    ] {
        assert_eq!(asked(&target), plain, "`{target}` explains `{document}`");
    }
    for target in ["../outside.md", "/etc/passwd"] {
        let refused = asked(target);
        assert!(
            refused.contains("is outside this repository"),
            "`{target}` is refused as outside this repository: {refused}"
        );
    }

    // A `./` spelling is a path and never an identifier, as in the verb.
    assert!(
        !asked("SPEC-FIX-api").contains("is not a document of this corpus"),
        "the identifier resolves bare"
    );
    assert_eq!(
        asked("./SPEC-FIX-api"),
        "./SPEC-FIX-api is not a document of this corpus\n",
        "`./SPEC-FIX-api` names a path, and no document is written there"
    );
}

/// [#2063](https://github.com/headwater-ai/headwater/issues/2063): the
/// `explain` tool answers a governed code file with the text that `headwater
/// explain` prints for it, and with no `structuredContent`. The verb prints
/// [`Surface::explain_code`], so this compares with that.
/// `explain_code_path.rs` in `headwater-cli` compares the tool with the binary.
#[test]
fn the_explain_tool_answers_a_governed_code_file_with_the_answer_of_the_verb() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let code = "src/ingest/mod.rs";
    let printed = server
        .surface
        .explain_code(&built.root, code)
        .expect("a governing edge reaches the file")
        .render(headwater_check::paint::ColorMode::Plain);
    assert!(printed.contains("  governed by "), "{printed}");
    for target in [code.to_string(), format!("./{code}")] {
        let response = once(
            &server,
            &calling("explain", &format!(r#"{{"target":{}}}"#, string(&target))),
        );
        assert_eq!(tool_text(&response), printed, "{target}");
        assert!(
            !response.contains("structuredContent"),
            "the answer is text only: {response}"
        );
    }
}

/// A row the walk could not read is not a document, and the `explain` tool
/// answers it with the sentence `headwater explain` refuses it in, never with
/// an explanation that says nothing is required of it (#1366). A symlink is
/// the row here, because it is the unwalkable kind a copy can make portably.
#[cfg(unix)]
#[test]
fn the_explain_tool_refuses_a_row_the_walk_could_not_read() {
    let scratch = Scratch::of(&fixtures_dir(), "explain-unwalkable");
    let link = "query/specs/link.md";
    std::os::unix::fs::symlink("api-design.md", scratch.0.join(link)).expect("the link is made");
    let built = fixture_tree_at(&scratch.0);
    let server = built.server(RECORDED_AT);
    let answer = content(&once(
        &server,
        &calling("explain", &format!(r#"{{"target":"{link}"}}"#)),
    ))
    .concat();
    assert_eq!(
        answer,
        format!(
            "`{link}` is a symlink to `api-design.md`, which the walk does not follow, so \
             `explain` prints nothing\n"
        ),
        "the tool refuses the row in the verb's sentence"
    );
}

/// The `related` tool refuses the row `explain` refuses, in the same
/// sentence with its own name as the verb, and never says the row "declares
/// no relation" or "is not a document" (#1366).
#[cfg(unix)]
#[test]
fn the_related_tool_refuses_a_row_the_walk_could_not_read() {
    let scratch = Scratch::of(&fixtures_dir(), "related-unwalkable");
    let link = "query/specs/link.md";
    std::os::unix::fs::symlink("api-design.md", scratch.0.join(link)).expect("the link is made");
    let built = fixture_tree_at(&scratch.0);
    let server = built.server(RECORDED_AT);
    let answer = content(&once(
        &server,
        &calling("related", &format!(r#"{{"target":"{link}"}}"#)),
    ))
    .concat();
    assert_eq!(
        answer,
        format!(
            "`{link}` is a symlink to `api-design.md`, which the walk does not follow, so \
             `related` prints nothing\n"
        ),
        "the tool refuses the row in the verb's sentence"
    );
}

/// `governing_docs_for_path` takes a code path, not a document, so a named
/// pipe under the tree is a path that no document governs, and the tool
/// answers so without opening it, with `pointers` present and empty (#1366).
#[cfg(unix)]
#[test]
fn governing_docs_for_path_answers_a_named_pipe_without_opening_it() {
    let scratch = Scratch::of(&fixtures_dir(), "governing-pipe");
    let pipe = "query/specs/pipe.md";
    let made = std::process::Command::new("mkfifo")
        .arg(scratch.0.join(pipe))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");
    let built = fixture_tree_at(&scratch.0);
    let server = built.server(RECORDED_AT);
    let answer = content(&once(
        &server,
        &calling(
            "governing_docs_for_path",
            &format!(r#"{{"path":"{pipe}"}}"#),
        ),
    ))
    .concat();
    assert_eq!(answer, format!("no document governs {pipe}\n"));
}

/// The one sentence every path route prints for a target outside the
/// repository (#1249), as `docs/interfaces/headwater-explain.md` writes it.
/// Stated here as a literal so the contract is read off the page, and checked
/// against the function that prints it so no route keeps a second wording.
fn outside(target: &str) -> String {
    format!("`{target}` is outside this repository, or is not a path it can read\n")
}

/// [#1249](https://github.com/headwater-ai/headwater/issues/1249): the
/// `related` and `governing_docs_for_path` tools read a path the way the
/// `explain` tool does. `./x`, `a/../x` and an absolute path under the root
/// answer what `x` answers, byte for byte, and a path that leaves the
/// repository gets the one outside sentence from all three tools.
///
/// The `governing_docs_for_path` half of this test is the other half of the
/// design HW-VER-0004 states, and this sentence binds its `cited_in` edge.
#[test]
fn the_related_and_governing_tools_read_every_spelling_of_a_path_as_explain_does() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let asked = |tool: &str, key: &str, target: &str| {
        let response = once(
            &server,
            &calling(tool, &format!(r#"{{"{key}":{}}}"#, string(target))),
        );
        let text = content(&response).concat();
        let structured = structured(&response).map(|answer| canonical(&answer.value));
        (text, structured)
    };

    let document = "query/specs/api-design.md";
    let (plain, _) = asked("related", "target", document);
    assert!(
        !plain.contains("is not a document of this corpus"),
        "the plain path is a document: {plain}"
    );
    let absolute = built.root.join(document).display().to_string();
    for target in [
        format!("./{document}"),
        format!("query/../{document}"),
        absolute,
    ] {
        assert_eq!(
            asked("related", "target", &target).0,
            plain,
            "`related {target}` answers what `related {document}` answers"
        );
    }
    assert_eq!(
        asked("related", "target", "./SPEC-FIX-api").0,
        "./SPEC-FIX-api is not a document of this corpus\n",
        "`./SPEC-FIX-api` names a path for `related` too, never the identifier"
    );

    let code = "src/ingest/mod.rs";
    let governed = asked("governing_docs_for_path", "path", code);
    assert!(
        !governed.0.contains("no document governs"),
        "the plain path is governed: {}",
        governed.0
    );
    let absolute = built.root.join(code).display().to_string();
    for target in [format!("./{code}"), format!("src/../{code}"), absolute] {
        assert_eq!(
            asked("governing_docs_for_path", "path", &target),
            governed,
            "`governing_docs_for_path {target}` answers what `{code}` answers, text and structure"
        );
    }

    for target in ["../outside.md", "/etc/passwd"] {
        assert_eq!(
            outside(target),
            format!("{}\n", headwater_query::outside_text(target)),
            "the function prints the documented sentence"
        );
        for (tool, key) in [
            ("explain", "target"),
            ("related", "target"),
            ("governing_docs_for_path", "path"),
        ] {
            assert_eq!(
                asked(tool, key, target).0,
                outside(target),
                "`{tool} {target}` is refused in the one outside sentence"
            );
        }
        let (_, refused) = asked("governing_docs_for_path", "path", target);
        let empty = headwater_yaml::load(r#"{"pointers":[]}"#).expect("it loads");
        assert_eq!(
            refused,
            Some(canonical(&empty.value)),
            "the refusal keeps the machine contract's member (#1248)"
        );
    }
}

/// [#1433](https://github.com/headwater-ai/headwater/issues/1433): a path that
/// reaches a governed file through a symlink inside the root is answered for
/// that file by `governing_docs_for_path` and by `route`, as the verb answers
/// it. A link that dangles keeps the lexical answer, and a link out of the
/// root keeps the one outside sentence of #1249.
#[cfg(unix)]
#[test]
fn the_governing_and_route_tools_read_a_link_inside_the_root_as_its_file() {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::of(
        &fixtures_dir(),
        "the_governing_and_route_tools_read_a_link_inside_the_root_as_its_file",
    );
    symlink("ingest/mod.rs", scratch.0.join("src/alias.rs")).expect("the file link");
    symlink("alias.rs", scratch.0.join("src/chain.rs")).expect("the chained link");
    symlink("ingest", scratch.0.join("src/linked")).expect("the directory link");
    symlink("missing.rs", scratch.0.join("src/dangling.rs")).expect("the dangling link");
    symlink("/etc/passwd", scratch.0.join("src/out.rs")).expect("the out link");
    // A link whose own spelling a pattern governs, onto a file nothing
    // governs: the governors of the spelling are kept beside the file's.
    std::fs::write(scratch.0.join("free.rs"), "").expect("the ungoverned file");
    symlink("../../free.rs", scratch.0.join("src/ingest/free-link.rs")).expect("the free link");
    let built = fixture_tree_at(&scratch.0);
    let server = built.server(RECORDED_AT);
    let asked = |tool: &str, key: &str, target: &str| {
        let response = once(
            &server,
            &calling(tool, &format!(r#"{{"{key}":{}}}"#, string(target))),
        );
        let text = content(&response).concat();
        let structured = structured(&response).map(|answer| canonical(&answer.value));
        (text, structured)
    };

    let code = "src/ingest/mod.rs";
    let governed = asked("governing_docs_for_path", "path", code);
    assert!(
        !governed.0.contains("no document governs"),
        "the file is governed: {}",
        governed.0
    );
    for link in ["src/alias.rs", "src/chain.rs", "src/linked/mod.rs"] {
        assert_eq!(
            asked("governing_docs_for_path", "path", link),
            governed,
            "`governing_docs_for_path {link}` answers what `{code}` answers"
        );
    }
    assert_eq!(
        asked("governing_docs_for_path", "path", "src/dangling.rs").0,
        "no document governs src/dangling.rs\n",
        "a dangling link is read as written"
    );
    assert_eq!(
        asked("governing_docs_for_path", "path", "src/out.rs").0,
        outside("src/out.rs"),
        "a link out of the root is refused in the one outside sentence"
    );
    let spelled = asked("governing_docs_for_path", "path", "src/ingest/absent.rs");
    assert!(
        !spelled.0.contains("no document governs"),
        "the pattern governs a name under it: {}",
        spelled.0
    );
    assert_eq!(
        asked("governing_docs_for_path", "path", "src/ingest/free-link.rs"),
        spelled,
        "a governed link onto an ungoverned file keeps the governors of its spelling"
    );

    let (plain, _) = asked("route", "task", &format!("edit {code}"));
    for link in ["src/alias.rs", "src/chain.rs", "src/linked/mod.rs"] {
        let (through, _) = asked("route", "task", &format!("edit {link}"));
        let pointers = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|line| line.contains(" — "))
                .map(str::to_string)
                .collect()
        };
        assert!(
            !pointers(&plain).is_empty(),
            "the route names a pointer: {plain}"
        );
        assert_eq!(
            pointers(&through),
            pointers(&plain),
            "`route edit {link}` names what `route edit {code}` names"
        );
    }
}

/// [#1314](https://github.com/headwater-ai/headwater/issues/1314): each path
/// tool tells a client every spelling of a path that it answers. An assistant
/// reads the argument's `description` in `tools/list` to choose what to send,
/// so a schema that names fewer spellings than the tool accepts tells it that a
/// working spelling does not work. For each of the three tools that read a
/// path, this calls the tool with `./x`, `d/../x` and the absolute path under
/// the root, asserts each answers what `x` answers, and asserts that the
/// argument's description names that spelling and the outside refusal.
#[test]
fn every_path_tool_describes_each_spelling_it_answers() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let asked = |tool: &str, key: &str, target: &str| {
        let response = once(
            &server,
            &calling(tool, &format!(r#"{{"{key}":{}}}"#, string(target))),
        );
        let text = content(&response).concat();
        let structured = structured(&response).map(|answer| canonical(&answer.value));
        (text, structured)
    };

    let listed = once(&server, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
    let listed = headwater_yaml::load(&listed).expect("a response is JSON");
    let tools = listed
        .value
        .as_map()
        .expect("an object")
        .get("result")
        .expect("a result")
        .value
        .as_map()
        .expect("an object")
        .get("tools")
        .expect("tools")
        .value
        .as_seq()
        .expect("a list");
    let described = |tool: &str, key: &str| -> String {
        let entry = tools
            .iter()
            .map(|entry| entry.value.as_map().expect("a tool is an object"))
            .find(|entry| {
                entry
                    .get("name")
                    .and_then(|name| name.value.as_scalar())
                    .is_some_and(|name| name.text == tool)
            })
            .unwrap_or_else(|| panic!("`{tool}` is listed"));
        entry
            .get("inputSchema")
            .expect("an input schema")
            .value
            .as_map()
            .expect("an object")
            .get("properties")
            .expect("properties")
            .value
            .as_map()
            .expect("an object")
            .get(key)
            .unwrap_or_else(|| panic!("`{tool}` takes `{key}`"))
            .value
            .as_map()
            .expect("an object")
            .get("description")
            .expect("a description")
            .value
            .as_scalar()
            .expect("a scalar")
            .text
            .clone()
    };

    for (tool, key, path, dir, identifier) in [
        (
            "explain",
            "target",
            "query/specs/api-design.md",
            "query",
            true,
        ),
        (
            "related",
            "target",
            "query/specs/api-design.md",
            "query",
            true,
        ),
        (
            "governing_docs_for_path",
            "path",
            "src/ingest/mod.rs",
            "src",
            false,
        ),
    ] {
        let plain = asked(tool, key, path);
        assert!(
            !plain.0.contains("is not a document of this corpus")
                && !plain.0.contains("no document governs"),
            "`{tool} {path}` has an answer: {}",
            plain.0
        );
        let absolute = built.root.join(path).display().to_string();
        let description = described(tool, key);
        for (target, named) in [
            (format!("./{path}"), "`./"),
            (format!("{dir}/../{path}"), "`..` segments"),
            (absolute, "absolute path under the repository root"),
        ] {
            assert_eq!(
                asked(tool, key, &target),
                plain,
                "`{tool} {target}` answers what `{tool} {path}` answers"
            );
            assert!(
                description.contains(named),
                "`{tool}` answers `{target}`, and its `{key}` description does not name \
                 {named:?}: {description:?}"
            );
        }
        assert!(
            description.contains("relative to the repository root"),
            "`{tool}` reads a relative path against the root, and says so: {description:?}"
        );
        assert!(
            description.contains("outside"),
            "`{tool}` refuses a path that leaves the repository, and says so: {description:?}"
        );
        assert_eq!(
            description.contains("identifier"),
            identifier,
            "`{tool}` names an identifier exactly when it resolves one: {description:?}"
        );
    }
}

/// The same reading under a relative root, which is what `headwater mcp
/// --root .` hands the server. Cargo runs this target from the crate
/// directory, so `fixtures` is the fixture tree. An absolute argument is
/// compared with that root made absolute, and a server that compared it
/// with `fixtures` as written would refuse it as outside the repository.
#[test]
fn the_explain_tool_reads_an_absolute_path_under_a_relative_root() {
    let built = fixture_tree();
    let relative = Path::new("fixtures");
    assert_eq!(
        relative.canonicalize().expect("the fixture tree is there"),
        fixtures_dir()
            .canonicalize()
            .expect("the fixture tree is there"),
        "the test runs from the crate directory"
    );
    let server = Server {
        root: relative,
        ..built.server(RECORDED_AT)
    };
    let asked = |target: &str| {
        content(&once(
            &server,
            &calling("explain", &format!(r#"{{"target":{}}}"#, string(target))),
        ))
        .concat()
    };
    let document = "query/specs/api-design.md";
    let absolute = fixtures_dir().join(document).display().to_string();
    assert_eq!(
        asked(&absolute),
        asked(document),
        "`{absolute}` explains `{document}` under the root `fixtures`"
    );
}

/// An argument each tool accepts, so that a call reaches the read behind it.
///
/// A `match` rather than one string for all seven: `check` refuses a path where a
/// format belongs, and a call that a tool refused proves nothing about what the
/// tool does when it runs. A tool this list does not name fails the suite,
/// which is what makes the next tool's author supply one.
fn an_argument_for(tool: &str) -> &'static str {
    match tool {
        "route" => "throttling",
        "explain" | "related" | "governing_docs_for_path" => "query/specs/api-design.md",
        "resolve_identifier" => "DR-FIX-0031",
        "check" | "kinds" => "text",
        other => panic!("{other} is registered and this suite has no argument for it"),
    }
}

/// A copy of the fixture tree that removes itself.
struct Scratch(PathBuf);

impl Scratch {
    fn of(from: &Path, case: &str) -> Self {
        let name = format!("headwater-query-{}-{case}", std::process::id());
        let at = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&at);
        copy(from, &at);
        Scratch(at)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the scratch tree is made");
    for entry in std::fs::read_dir(from).expect("the fixture tree") {
        let entry = entry.expect("an entry").path();
        let target = to.join(entry.file_name().expect("a name"));
        match entry.is_dir() {
            true => copy(&entry, &target),
            false => {
                std::fs::copy(&entry, &target).expect("a fixture is copied");
            }
        }
    }
}

/// The tree the server ran over is the tree it found.
///
/// The read-only property is a claim about the filesystem, so it is asserted
/// against the filesystem: every path under the fixture tree, and its bytes,
/// before and after a session that calls every registered tool.
///
/// The `check` tool is why this snapshot covers a directory rather than the
/// documents. A run with a cache writes its store into the checkout, and the
/// store would land here as a new path under the fixture tree. So this test is
/// what holds the module's claim that the tool uses no cache, and it is the
/// only thing that holds it.
///
/// The session reads a private copy of the whole fixture tree, `src/`
/// included, and the snapshots are taken of that copy. The checked-in tree is
/// not private: under `HEADWATER_BLESS=1` a sibling case rewrites `query.mcp`
/// in it, and a snapshot taken there fails on bytes this session never wrote
/// (#1038). The copy is keyed on the pid and the case name, because cargo runs
/// the cases of one binary as threads of one process.
#[test]
fn a_session_writes_nothing_to_the_corpus_it_reads() {
    fn snapshot(at: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = Vec::new();
        let mut stack = vec![at.to_path_buf()];
        while let Some(path) = stack.pop() {
            for entry in std::fs::read_dir(&path).expect("the fixture tree") {
                let entry = entry.expect("an entry").path();
                match entry.is_dir() {
                    true => stack.push(entry),
                    false => {
                        let bytes = std::fs::read(&entry).expect("a fixture");
                        found.push((entry, bytes));
                    }
                }
            }
        }
        found.sort();
        found
    }

    let scratch = Scratch::of(
        &fixtures_dir(),
        "a_session_writes_nothing_to_the_corpus_it_reads",
    );
    // Two markers exist in the copy and nowhere else: a file under the corpus
    // root, and a claim in the store. The session reads the census and the
    // claims that `built` holds, so the two assertions below hold only when
    // both of them were read from the copy that this case snapshots. Without
    // them, a corpus or a claim store read from `fixtures_dir()` would leave
    // this case green while it snapshots a tree nothing reads.
    let marker = "query/notes/scratch-marker.md";
    std::fs::write(scratch.0.join(marker), "# A marker in the copy\n").expect("the marker");
    let store = scratch.0.join(headwater_check::claim::STORE).join("marker");
    std::fs::create_dir_all(&store).expect("the claim store");
    std::fs::write(store.join("MARK-0001"), "scratch-copy\n").expect("the claim");
    let before = snapshot(&scratch.0);
    let built = fixture_tree_at(&scratch.0);
    let rows = &built.census.rows;
    assert!(
        rows.iter().any(|row| row.path.ends_with(marker)),
        "the census did not read the copy at {}",
        scratch.0.display()
    );
    assert_eq!(
        built.claims.claimant("marker", "MARK-0001"),
        Some("scratch-copy"),
        "the claims were not read from the copy at {}",
        scratch.0.display()
    );
    let server = built.server(RECORDED_AT);
    for tool in &QUERY_CLASS {
        // `refresh` takes no argument, and a walk is a read too.
        let arguments = match tool.arguments.first() {
            Some(argument) => format!(
                r#"{{"{}":"{}"}}"#,
                argument.name,
                an_argument_for(tool.name)
            ),
            None => "{}".to_string(),
        };
        let response = once(&server, &calling(tool.name, &arguments));
        // A refused call reads nothing and therefore writes nothing, which
        // would make this test pass for the wrong reason.
        assert!(
            !response.contains(r#""error""#),
            "{}: {response}",
            tool.name
        );
    }
    assert_eq!(before, snapshot(&scratch.0));
}

/// The document path both structured cases add: it holds ` (`, which the text
/// form split early.
const PAREN_PATH: &str = "query/decisions/a (draft) note.md";

/// A private copy of the fixture tree with one more document at
/// [`PAREN_PATH`], named `name`, summarized by `summary`, and governing
/// `src/ingest/mod.rs`. The checked-in taxonomy declares `title` in the `name`
/// role (HW-DR-0109 added it, for the title case of the recorded reads), so a
/// pointer renders as `path (name) — summary`.
fn a_corpus_with_one_named_document(case: &str, name: &str, summary: &str) -> (Scratch, Built) {
    let scratch = Scratch::of(&fixtures_dir(), case);
    let declared = std::fs::read_to_string(scratch.0.join("query.taxonomy.yml"))
        .expect("the fixture taxonomy");
    assert!(
        declared.contains("  title:\n    role: name\n"),
        "the fixture taxonomy declares a facet in the name role"
    );
    std::fs::write(
        scratch.0.join(PAREN_PATH),
        format!(
            "---\nid: DR-FIX-0099\ntitle: {name}\nstatus: current\nstatus_since: 2026-02-01\nsummary: {summary}\nprovenance:\n  warrant: accepted\n  accepted_by: the fixture tree\nrelations:\n  governs:\n    - src/ingest/mod.rs\n---\n\n# {name}\n\nA document whose path, name and summary the text form cannot carry.\n"
        ),
    )
    .expect("the document");
    let built = fixture_tree_at(&scratch.0);
    (scratch, built)
}

/// A mapping with one member removed, and any other value as it stands.
fn without(value: &Value, key: &str) -> Value {
    match value {
        Value::Map(map) => Value::Map(headwater_yaml::Mapping::new(
            map.iter()
                .filter(|entry| entry.key.value != key)
                .cloned()
                .collect(),
        )),
        other => other.clone(),
    }
}

/// Every string under a value, with the path of members that reaches it.
fn strings_under(value: &Value, at: &str, found: &mut Vec<(String, String)>) {
    match value {
        Value::Scalar(scalar) => found.push((at.to_string(), scalar.text.clone())),
        Value::Seq(items) => {
            for (index, item) in items.iter().enumerate() {
                strings_under(&item.value, &format!("{at}[{index}]"), found);
            }
        }
        Value::Map(map) => {
            for entry in map {
                strings_under(
                    &entry.value.value,
                    &format!("{at}.{}", entry.key.value),
                    found,
                );
            }
        }
    }
}

/// A path with ` (` in it, a name with spaces and a summary past eighty
/// columns come back exactly from `structuredContent`, and the text block
/// shows the pointer on one line (#1248).
///
/// The text form cannot carry these three faithfully. A client that took the
/// path up to the first ` (` split `a (draft) note.md` early, and a fold at
/// eighty columns put the tail of the summary on a line indented as evidence
/// is, which a client then read as evidence. The summary is written so that
/// the fold at eighty columns would begin its continuation with `governs`.
#[test]
fn a_route_answer_carries_its_pointers_as_structured_content() {
    let path = PAREN_PATH;
    let name = "Quota notes at the edge";
    let summary = "why the quota governs each retry of a tenant, and what quarantine throttling does at the edge";
    let (_scratch, built) = a_corpus_with_one_named_document(
        "a_route_answer_carries_its_pointers_as_structured_content",
        name,
        summary,
    );
    let server = built.server(RECORDED_AT);

    let response = once(
        &server,
        &calling(
            "route",
            r#"{"task":"why is quarantine throttling one quota rule"}"#,
        ),
    );
    let text = tool_text(&response);
    let answer = structured(&response).expect("the route answer carries structuredContent");
    let pointer = pointers_of(&answer)
        .into_iter()
        .find(|pointer| member(pointer, "path").as_deref() == Some(path))
        .unwrap_or_else(|| panic!("the route offers {path}: {text}"));
    assert_eq!(member(&pointer, "name").as_deref(), Some(name));
    assert_eq!(member(&pointer, "summary").as_deref(), Some(summary));
    assert!(
        text.lines()
            .any(|line| line.contains(path) && line.ends_with(summary)),
        "the pointer is one line of the text block: {text}"
    );
    // The member is the `route --json` document for the same task less its
    // `text`, which is folded for a terminal, so one parser reads both.
    let route = built.surface().route(
        "why is quarantine throttling one quota rule",
        headwater_query::Budget::default(),
    );
    let document =
        headwater_yaml::load(&headwater_query::json::route(&route)).expect("route --json is JSON");
    assert!(
        member(&answer, "text").is_none(),
        "structuredContent carries no folded text"
    );
    assert_eq!(
        canonical(&answer.value),
        canonical(&without(&document.value, "text")),
        "structuredContent is the route --json document less its text"
    );

    let response = once(
        &server,
        &calling("governing_docs_for_path", r#"{"path":"src/ingest/mod.rs"}"#),
    );
    let answer = structured(&response).expect("the governing answer carries structuredContent");
    let pointer = pointers_of(&answer)
        .into_iter()
        .find(|pointer| member(pointer, "path").as_deref() == Some(path))
        .unwrap_or_else(|| panic!("{path} governs src/ingest/mod.rs: {response}"));
    assert_eq!(member(&pointer, "name").as_deref(), Some(name));
    assert_eq!(member(&pointer, "summary").as_deref(), Some(summary));
}

/// No string under `structuredContent` holds a newline, even where a name is
/// longer than the fold width (#1248). A fold inside a structured member is a
/// newline a client reads as a second line, and `route --json` folds its
/// `text` at eighty columns, so that member stays out of the MCP answer.
#[test]
fn no_string_under_structured_content_is_folded() {
    let name = "Quota notes at the edge, and why each retry of a tenant answers to one rule and never to two";
    assert!(name.chars().count() > 80, "the name is past the fold width");
    let summary = "why the quota governs each retry of a tenant, and what quarantine throttling does at the edge";
    let (_scratch, built) = a_corpus_with_one_named_document(
        "no_string_under_structured_content_is_folded",
        name,
        summary,
    );
    let server = built.server(RECORDED_AT);
    for (tool, arguments) in [
        (
            "route",
            r#"{"task":"why is quarantine throttling one quota rule"}"#,
        ),
        ("governing_docs_for_path", r#"{"path":"src/ingest/mod.rs"}"#),
    ] {
        let response = once(&server, &calling(tool, arguments));
        let answer = structured(&response).expect("the answer carries structuredContent");
        assert!(
            pointers_of(&answer)
                .iter()
                .any(|pointer| member(pointer, "name").as_deref() == Some(name)),
            "{tool} names the long-named document: {response}"
        );
        let mut found = Vec::new();
        strings_under(&answer.value, "structuredContent", &mut found);
        for (at, text) in &found {
            assert!(
                !text.contains('\n'),
                "{tool}: {at} holds a newline: {text:?}"
            );
        }
    }
}

/// The `kinds` tool answers the kinds of the server's taxonomy, in the bytes
/// the one renderer writes, and refuses a call that names no format (#1580).
///
/// The fixture taxonomy has one abstract kind, a concrete kind with no shelf,
/// and a kind whose purpose arrives through its parent. Each of those is a
/// line a renderer could get wrong in a way the others would not show.
#[test]
fn the_kinds_tool_answers_the_bytes_of_the_one_renderer() {
    let built = fixture_tree();
    let server = built.server(RECORDED_AT);
    let response = once(&server, &calling("kinds", r#"{"format":"text"}"#));
    let answer = content(&response).concat();
    let expected =
        headwater_query::kinds::Kinds::of("query-fixture", "0.0.0", &built.shape, &built.taxonomy);
    assert_eq!(answer, expected.text(), "{response}");

    // The abstract parent is counted and is never offered as a draft.
    assert!(
        answer.starts_with(
            "query-fixture 0.0.0: 4 kind(s) a document can be, and 1 abstract kind(s) no \
             document is: governed_document\n"
        ),
        "{answer}"
    );
    assert!(
        !answer.contains("headwater new governed_document"),
        "{answer}"
    );
    assert!(!answer.contains("\ngoverned_document\n"), "{answer}");
    // A purpose inherited through `is_a`, and facets inherited from the
    // abstract root.
    let runbook = answer
        .split("\n\n")
        .find(|block| block.starts_with("runbook\n"))
        .expect("runbook is listed");
    assert!(
        runbook.contains("  purpose   procedure: enable a reader to carry out a task correctly\n"),
        "{runbook}"
    );
    assert!(
        runbook.contains("  facets    status, status_since, summary\n"),
        "{runbook}"
    );
    assert!(
        runbook.contains("  shelf     runbooks (query/runbooks/**)\n"),
        "{runbook}"
    );
    assert!(
        runbook.contains("  draft     headwater new runbook --title \"<title>\"\n"),
        "{runbook}"
    );
    // A concrete kind that no shelf carries has nowhere to be drafted.
    let operations = answer
        .split("\n\n")
        .find(|block| block.starts_with("operations_document\n"))
        .expect("operations_document is listed");
    assert!(
        operations.contains("  draft     (no shelf can place one)\n"),
        "{operations}"
    );
    // The when line is the gap sentence for every kind, and nothing else.
    assert_eq!(answer.matches("  when      ").count(), 4, "{answer}");
    let gap = format!("  when      {}\n", headwater_query::kinds::UNDECLARED_WHEN);
    assert_eq!(answer.matches(&gap).count(), 4, "{answer}");

    // The structured answer is the `--json` document.
    assert!(
        structured(&response).is_some(),
        "the kinds answer carries structuredContent: {response}"
    );
    assert!(
        response.contains(&format!(
            r#""structuredContent":{}"#,
            expected.json().render()
        )),
        "{response}"
    );

    // `json` answers the same content, and an unknown format and a missing one
    // are refused by name.
    let json = content(&once(&server, &calling("kinds", r#"{"format":"json"}"#))).concat();
    assert_eq!(json, expected.json().render_pretty());
    let response = once(&server, &calling("kinds", r#"{"format":"yaml"}"#));
    assert!(
        response.contains("`kinds` takes a format, one of text, json"),
        "{response}"
    );
    let response = once(&server, &calling("kinds", "{}"));
    assert!(response.contains("format"), "{response}");
    assert!(!response.contains("query-fixture 0.0.0"), "{response}");
}

// # A walk that the tree has left, and the refresh that takes a new one (#2195)
//
// Each case below reads a private copy of the fixture tree through a loader
// that walks the copy again whenever it is asked, as `headwater mcp` does. An
// edit is made with `std::fs`, outside the protocol, and every edit changes the
// size of the file, because the detector compares metadata and two writes of
// one size inside one tick of a coarse clock read as one.

/// A walk a case owns: the tree read from a private copy, at the recorded date.
struct Owned(Built);

impl Walk for Owned {
    fn view(&self, answer: &mut dyn FnMut(&Server<'_>)) {
        answer(&self.0.server(RECORDED_AT));
    }
}

/// A session over a private copy of the fixture tree, whose every walk reads
/// the copy again under `exclusions`.
fn live(case: &str, exclusions: &[(&str, &str)]) -> (Scratch, Session<'static>) {
    let scratch = Scratch::of(&fixtures_dir(), case);
    let at = scratch.0.clone();
    let exclusions: Vec<(String, String)> = exclusions
        .iter()
        .map(|(path, why)| (path.to_string(), why.to_string()))
        .collect();
    let load = move || -> Result<Box<dyn Walk>, String> {
        loaded_from(&at, &exclusions).map(|built| Box::new(Owned(built)) as Box<dyn Walk>)
    };
    let first = load.clone();
    let session = Session::open(&scratch.0, Box::new(load), first).expect("the first walk loads");
    (scratch, session)
}

/// The path of the document the decisive case adds, under the corpus root.
const ADDED: &str = "query/decisions/stale-walk.md";

/// A document the fixture taxonomy types, carrying `id`.
fn document(id: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: A decision the walk never saw\nstatus: current\nstatus_since: 2026-02-01\nsummary: A decision written after the server walked the tree.\nprovenance:\n  warrant: accepted\n  accepted_by: the fixture tree\n---\n\n# A decision the walk never saw\n\nWritten outside the protocol.\n"
    )
}

/// `_meta.headwater` of a result, which every read answer carries.
fn walk_meta(response: &str) -> Spanned<Value> {
    headwater_yaml::load(response)
        .expect("a response is JSON")
        .value
        .as_map()
        .expect("an object")
        .get("result")
        .expect("a result rather than an error")
        .value
        .as_map()
        .expect("an object")
        .get("_meta")
        .unwrap_or_else(|| panic!("no `_meta` on {response}"))
        .value
        .as_map()
        .expect("an object")
        .get("headwater")
        .unwrap_or_else(|| panic!("no `_meta.headwater` on {response}"))
        .clone()
}

/// `_meta.headwater.stale` as three sorted lists, or `None` where it is null.
fn stale_of(response: &str) -> Option<[Vec<String>; 3]> {
    let meta = walk_meta(response);
    let stale = meta
        .value
        .as_map()
        .expect("an object")
        .get("stale")
        .expect("`stale`, always");
    if stale
        .value
        .as_scalar()
        .is_some_and(|scalar| scalar.text == "null")
    {
        return None;
    }
    let list = |key: &str| -> Vec<String> {
        stale
            .value
            .as_map()
            .expect("an object")
            .get(key)
            .unwrap_or_else(|| panic!("`stale.{key}`"))
            .value
            .as_seq()
            .expect("a list")
            .iter()
            .map(|item| item.value.as_scalar().expect("a path").text.clone())
            .collect()
    };
    Some([list("changed"), list("added"), list("deleted")])
}

/// The last content block of a result names `refresh` exactly where the walk
/// is stale, and the first block is the answer either way.
fn notice(response: &str) -> Option<String> {
    let blocks = content(response);
    match blocks.len() {
        1 => None,
        2 => Some(blocks[1].clone()),
        n => panic!("{n} blocks in {response}"),
    }
}

/// The request that calls a tool with no arguments.
fn calling_bare(tool: &str) -> String {
    format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{tool}"}}}}"#)
}

/// The one decisive case: an outside edit is named on every read until a
/// refresh, and the refresh answers the new tree.
#[test]
fn a_read_after_an_edit_outside_the_protocol_names_its_stale_walk_and_refresh_answers_the_new_tree()
{
    let (scratch, mut held) = live("stale-walk-decisive", &[]);
    let resolve = calling("resolve_identifier", r#"{"id":"DR-FIX-0099"}"#);
    let route = calling("route", r#"{"task":"a decision the walk never saw"}"#);

    // Fresh: not found, a walk named, and nothing stale.
    let before = mcp::respond(&mut held, &resolve).expect("a response");
    assert_eq!(content(&before)[0], "no document carries DR-FIX-0099\n");
    assert_eq!(stale_of(&before), None, "{before}");
    assert_eq!(notice(&before), None, "{before}");
    let tree = member(&walk_meta(&before), "tree").expect("the walk's tree digest");
    assert!(tree.starts_with("sha256:"), "{tree}");
    assert!(member(&walk_meta(&before), "lock").is_some(), "{before}");

    std::fs::write(scratch.0.join(ADDED), document("DR-FIX-0099")).expect("the edit");

    // Stale: each read still answers from the old walk, says which file is
    // new, and ends with a block that names `refresh`.
    for request in [&resolve, &route] {
        let response = mcp::respond(&mut held, request).expect("a response");
        let stale = stale_of(&response).unwrap_or_else(|| panic!("not stale: {response}"));
        assert_eq!(
            stale,
            [vec![], vec![ADDED.to_string()], vec![]],
            "{response}"
        );
        let said = notice(&response).unwrap_or_else(|| panic!("no notice: {response}"));
        assert!(said.contains("`refresh`"), "{said}");
        assert_eq!(
            member(&walk_meta(&response), "tree").as_deref(),
            Some(tree.as_str())
        );
    }
    let response = mcp::respond(&mut held, &resolve).expect("a response");
    assert_eq!(content(&response)[0], "no document carries DR-FIX-0099\n");

    // The refresh: a new walk, with the tree before and after and the path.
    let refreshed = mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    assert!(!refreshed.contains(r#""error""#), "{refreshed}");
    let answer = structured(&refreshed).expect("refresh answers structured content");
    let digest = |side: &str| {
        let node = answer
            .value
            .as_map()
            .expect("an object")
            .get(side)
            .expect(side)
            .clone();
        (
            member(&node, "tree").expect("tree"),
            member(&node, "lock").expect("lock"),
        )
    };
    assert_eq!(digest("before").0, tree);
    assert_ne!(digest("before").0, digest("after").0, "{refreshed}");
    assert_eq!(
        digest("before").1,
        digest("after").1,
        "the taxonomy did not move"
    );
    let changed: Vec<String> = answer
        .value
        .as_map()
        .expect("an object")
        .get("changed")
        .expect("changed")
        .value
        .as_seq()
        .expect("a list")
        .iter()
        .map(|item| item.value.as_scalar().expect("a path").text.clone())
        .collect();
    assert_eq!(changed, vec![ADDED.to_string()], "{refreshed}");

    // The new walk: found, and nothing stale.
    let after = mcp::respond(&mut held, &resolve).expect("a response");
    assert!(content(&after)[0].contains(ADDED), "{after}");
    assert_eq!(stale_of(&after), None, "{after}");
    assert_eq!(notice(&after), None, "{after}");
    assert_eq!(member(&walk_meta(&after), "tree"), Some(digest("after").0));
}

/// An edit to a file the walk read, which keeps its path, is `changed`.
#[test]
fn an_edited_file_makes_the_walk_stale() {
    let (scratch, mut held) = live("stale-walk-edit", &[]);
    let path = "query/specs/api-design.md";
    let mut bytes = std::fs::read_to_string(scratch.0.join(path)).expect("the document");
    bytes.push_str("\nOne more line, which changes the size.\n");
    std::fs::write(scratch.0.join(path), bytes).expect("the edit");
    let response =
        mcp::respond(&mut held, &calling("route", r#"{"task":"throttling"}"#)).expect("a response");
    assert_eq!(
        stale_of(&response),
        Some([vec![path.to_string()], vec![], vec![]])
    );
    assert!(
        notice(&response).is_some_and(|said| said.contains("`refresh`")),
        "{response}"
    );

    // A refresh names the edited row, whose bytes moved and whose path did
    // not, so only the row comparison can name it.
    let refreshed = mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    let answer = structured(&refreshed).expect("refresh answers structured content");
    let changed: Vec<String> = answer
        .value
        .as_map()
        .expect("an object")
        .get("changed")
        .expect("changed")
        .value
        .as_seq()
        .expect("a list")
        .iter()
        .map(|item| item.value.as_scalar().expect("a path").text.clone())
        .collect();
    assert_eq!(changed, vec![path.to_string()], "{refreshed}");
}

/// A file the walk read that is gone is `deleted`.
#[test]
fn a_deleted_file_makes_the_walk_stale() {
    let (scratch, mut held) = live("stale-walk-delete", &[]);
    let path = "query/notes/orphan.md";
    std::fs::remove_file(scratch.0.join(path)).expect("the delete");
    let response = mcp::respond(&mut held, &calling("resolve_identifier", r#"{"id":"X"}"#))
        .expect("a response");
    assert_eq!(
        stale_of(&response),
        Some([vec![], vec![], vec![path.to_string()]])
    );
}

/// A file under a corpus exclusion is not content, so an edit, an add or a
/// delete there leaves the walk fresh. The same edit outside the exclusion is
/// stale, which is what shows the exclusion and not the detector did this.
#[test]
fn an_edit_under_a_corpus_exclusion_reports_nothing_stale() {
    let (scratch, mut held) = live("stale-walk-excluded", &[("query/notes/**", "scratch")]);
    let mut bytes = std::fs::read_to_string(scratch.0.join("query/notes/orphan.md")).expect("it");
    bytes.push_str("\nAn edit under the exclusion.\n");
    std::fs::write(scratch.0.join("query/notes/orphan.md"), &bytes).expect("the edit");
    std::fs::write(scratch.0.join("query/notes/new.md"), "a new file\n").expect("the add");
    let response =
        mcp::respond(&mut held, &calling("route", r#"{"task":"throttling"}"#)).expect("a response");
    assert_eq!(stale_of(&response), None, "{response}");
    assert_eq!(notice(&response), None, "{response}");

    std::fs::write(scratch.0.join("query/runbooks/new.md"), "a new file\n").expect("the add");
    let response =
        mcp::respond(&mut held, &calling("route", r#"{"task":"throttling"}"#)).expect("a response");
    let added = vec!["query/runbooks/new.md".to_string()];
    assert_eq!(
        stale_of(&response),
        Some([vec![], added, vec![]]),
        "{response}"
    );
}

/// An edit to the taxonomy moves no row of the census, so the tree digest
/// alone would say nothing moved. The walk is stale by the file, and refresh
/// reports the lock before and after and names the file.
#[test]
fn a_taxonomy_edit_is_a_lock_change_that_refresh_reports() {
    let (scratch, mut held) = live("stale-walk-taxonomy", &[]);
    let path = "query.taxonomy.yml";
    let mut bytes = std::fs::read_to_string(scratch.0.join(path)).expect("the taxonomy");
    bytes.push_str("\n# A comment, which moves the bytes and nothing the reader reads.\n");
    std::fs::write(scratch.0.join(path), bytes).expect("the edit");

    let response =
        mcp::respond(&mut held, &calling("kinds", r#"{"format":"text"}"#)).expect("a response");
    assert_eq!(
        stale_of(&response),
        Some([vec![path.to_string()], vec![], vec![]])
    );

    let refreshed = mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    let answer = structured(&refreshed).expect("structured content");
    let side = |name: &str| {
        answer
            .value
            .as_map()
            .expect("an object")
            .get(name)
            .expect(name)
            .clone()
    };
    assert_eq!(
        member(&side("before"), "tree"),
        member(&side("after"), "tree")
    );
    assert_ne!(
        member(&side("before"), "lock"),
        member(&side("after"), "lock")
    );
    assert!(tool_text_any(&refreshed).contains(path), "{refreshed}");
}

/// The first block of a result, which may be followed by a notice.
fn tool_text_any(response: &str) -> String {
    content(response).into_iter().next().expect("a block")
}

/// A refresh whose load fails answers the load error as a failed tool result,
/// and the server then answers no call from the walk it held until a refresh
/// succeeds. The table of tools still answers.
#[test]
fn a_refresh_over_a_broken_taxonomy_answers_the_error_and_refuses_until_a_good_refresh() {
    let (scratch, mut held) = live("stale-walk-broken", &[]);
    let path = scratch.0.join("query.taxonomy.yml");
    let good = std::fs::read_to_string(&path).expect("the taxonomy");
    std::fs::write(&path, "shelves: [\n").expect("the break");

    let refreshed = mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    assert!(refreshed.contains(r#""isError":true"#), "{refreshed}");
    assert!(
        tool_text_any(&refreshed).contains("the fixture taxonomy is not YAML"),
        "{refreshed}"
    );

    for request in [
        calling("resolve_identifier", r#"{"id":"DR-FIX-0031"}"#),
        calling("route", r#"{"task":"throttling"}"#),
        calling("kinds", r#"{"format":"text"}"#),
    ] {
        let response = mcp::respond(&mut held, &request).expect("a response");
        assert!(response.contains("-32000"), "{request}: {response}");
        assert!(response.contains("`refresh`"), "{request}: {response}");
        assert!(
            response.contains("the fixture taxonomy is not YAML"),
            "{response}"
        );
        assert!(
            !response.contains("DR-FIX-0031"),
            "never the old walk: {response}"
        );
    }
    let listed = mcp::respond(
        &mut held,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    )
    .expect("a response");
    assert!(!listed.contains(r#""error""#), "{listed}");

    std::fs::write(&path, good).expect("the repair");
    let refreshed = mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    assert!(refreshed.contains(r#""isError":false"#), "{refreshed}");
    let response = mcp::respond(
        &mut held,
        &calling("resolve_identifier", r#"{"id":"DR-FIX-0031"}"#),
    )
    .expect("a response");
    assert!(!response.contains("-32000"), "{response}");
    assert!(
        content(&response)[0].contains("edge-throttling.md"),
        "{response}"
    );
}

/// `refresh` is a read of the query class: registered on the default server,
/// taking no argument, and annotated as one that writes nothing.
#[test]
fn refresh_is_registered_in_the_query_class_and_takes_no_argument() {
    let refresh = QUERY_CLASS
        .iter()
        .find(|tool| tool.name == "refresh")
        .expect("`refresh` is in the query class");
    assert!(!refresh.writes);
    assert!(refresh.arguments.is_empty());
    assert!(
        refresh.description.contains("stale"),
        "{}",
        refresh.description
    );
}

/// A session whose first load and every reload write `ADDED` once they have
/// read the tree, when `edit_first` and `edit_reload` say so.
fn editing_during_loads(
    case: &str,
    edit_first: bool,
    edit_reload: bool,
) -> (Scratch, Session<'static>) {
    let scratch = Scratch::of(&fixtures_dir(), case);
    let loader = move |at: std::path::PathBuf, edit: bool, id: &'static str| {
        move || -> Result<Box<dyn Walk>, String> {
            let built = loaded_from(&at, &[])?;
            if edit {
                std::fs::write(at.join(ADDED), document(id)).expect("the edit during the load");
            }
            Ok(Box::new(Owned(built)) as Box<dyn Walk>)
        }
    };
    let first = loader(scratch.0.clone(), edit_first, "DR-FIX-0097");
    let reload = loader(scratch.0.clone(), edit_reload, "DR-FIX-0098");
    let session = Session::open(&scratch.0, Box::new(reload), first).expect("the first walk loads");
    (scratch, session)
}

/// The stamp a walk is compared against is taken before its load begins, so
/// an edit made while the load runs is stale in the walk that load returns,
/// and is never counted as part of it. Held at start-up and at a refresh.
#[test]
fn an_edit_made_during_a_load_is_stale_in_the_walk_that_load_returns() {
    let route = calling("route", r#"{"task":"throttling"}"#);
    let (_scratch, mut held) = editing_during_loads("stale-walk-during-open", true, false);
    let response = mcp::respond(&mut held, &route).expect("a response");
    assert_eq!(
        stale_of(&response),
        Some([vec![], vec![ADDED.to_string()], vec![]]),
        "an edit during the first load: {response}"
    );

    let (_scratch, mut held) = editing_during_loads("stale-walk-during-refresh", false, true);
    mcp::respond(&mut held, &calling_bare("refresh")).expect("a response");
    let response = mcp::respond(&mut held, &route).expect("a response");
    assert_eq!(
        stale_of(&response),
        Some([vec![], vec![ADDED.to_string()], vec![]]),
        "an edit during a refresh: {response}"
    );
}
