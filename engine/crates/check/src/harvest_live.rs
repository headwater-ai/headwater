// SPDX-License-Identifier: Apache-2.0
//! The three rules of a live `harvests` entry: `harvest.live.unread`,
//! `harvest.live.cycle` and `harvest.live.outside_export`.
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! decides that a `harvests` entry can name a corpus in the same repository
//! and one export that the corpus declares. The engine then reads that corpus
//! from the tree, and no file and no digest stands between the two.
//!
//! # Two readings, and only this layer takes the second
//!
//! The load binds an anchor into a live source from the sibling's lock alone:
//! an identifier that one of the sibling's identifier schemes admits binds,
//! and no document of the sibling is read. That is what `headwater route`
//! pays, and the record rules that a live entry adds nothing to a route
//! query. Whether the named export carries the identifier is the second
//! reading. It derives the export from the sibling's tree, and it is taken
//! here, once for each run of the checks, and by no other verb (the parent
//! ruling of 2026-12-04 on [#2219](https://github.com/headwater-ai/headwater/issues/2219)).
//!
//! This crate cannot load a corpus: `headwater-api` depends on it and not the
//! other way round. So the caller hands each entry over as a [`Live`] that
//! carries a [`Derive`], and [`read`] calls it. A run that never reaches
//! [`read`] derives nothing.
//!
//! # The three rules
//!
//! - [`UNREAD`]: the sibling did not resolve. Its lock is absent or broken,
//!   its taxonomy did not read, its path leaves the git top level, it declares
//!   no export of the name, or the tier is in no git work tree. The finding
//!   names the corpus, and the tier never gets a smaller answer in silence.
//! - [`CYCLE`]: the entry is on a cycle of live entries. The finding names
//!   every corpus on the cycle, and no entry on it binds.
//! - [`OUTSIDE`]: an edge names an identifier that the sibling's schemes
//!   admit and the named export does not carry. The finding says which of two
//!   cases it is, because this reader holds the whole sibling: a document of
//!   the sibling holds the identifier and the export withholds it, or no
//!   document of the sibling holds it. The pinned form answers the first case
//!   with a `Withheld` target, which no rule reports. The live form does not
//!   reuse that answer, because HW-DR-0127 rules that an anchor outside the
//!   export is a finding.
//!
//! # Uncached
//!
//! Each verdict depends on the bytes of a corpus outside this one, which no
//! instance reads. So the rules create no instance and enter the findings
//! list on every run, for the reason [`crate::harvest`] gives. Each entry
//! joins the read set with no digest, under a path that names the entry, the
//! corpus and the export. An input with no digest stops `headwater gate`, so
//! a gate never carries a verdict across a tier that reads a sibling live. A
//! gate hashes files and loads no corpus, so it cannot take the second
//! reading again, and a digest it cannot compare would carry a verdict over a
//! sibling that moved.

use crate::finding::{Finding, Severity};
use crate::instance::Input;
use crate::scope::Scope;
use headwater_graph::edges::Edge;
use headwater_graph::Target;
use headwater_resolve::package::CONSUMER;
use std::sync::Arc;

pub const UNREAD: &str = "harvest.live.unread";
pub const CYCLE: &str = "harvest.live.cycle";
pub const OUTSIDE: &str = "harvest.live.outside_export";

/// The grain of all three rules: a fact about an entry the consumer declares,
/// read against a corpus beside this one, so none creates an instance.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`read`] reached a verdict, for each of the three rules.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: a front-matter schema has no instance to hold these against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// What the named export of a sibling corpus holds, as one run derived it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    /// The digest of the bytes of the derived export.
    pub digest: String,
    /// Every document identity the export carries.
    pub carried: Vec<String>,
    /// Every document identity the sibling holds, carried or withheld.
    pub held: Vec<String>,
}

/// The second reading of one entry: load the sibling, derive the named
/// export, and say what it holds, or say why the sibling did not resolve.
pub type Derive = Arc<dyn Fn() -> Result<Derived, String> + Send + Sync>;

/// What the load decided about one live entry.
#[derive(Clone)]
pub enum State {
    /// The sibling's lock read, and the entry's resolver binds from its
    /// identifier schemes. The export is derived when [`read`] asks.
    Bound(Derive),
    /// The entry is on a cycle of live entries. Every corpus on the cycle, in
    /// reading order from this one, as paths from the git top level.
    Cycle(Vec<String>),
    /// The entry binds nothing, and why.
    Unread(String),
}

/// The live half of a [`crate::harvest::Harvest`].
#[derive(Clone)]
pub struct Live {
    /// The root of the sibling corpus, as the entry declares it: a path from
    /// the git top level.
    pub corpus: String,
    /// The name of the export the entry reads.
    pub export: String,
    /// The anchor resolver the entry supplies.
    pub resolver: String,
    /// The root of the sibling as a path from this corpus's root, where it is
    /// under that root, so that a watcher of this tree can watch it. `None`
    /// for a sibling beside or above this root.
    pub beside: Option<String>,
    pub state: State,
}

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match &self.state {
            State::Bound(_) => "Bound".to_string(),
            State::Cycle(corpora) => format!("Cycle({corpora:?})"),
            State::Unread(why) => format!("Unread({why:?})"),
        };
        f.debug_struct("Live")
            .field("corpus", &self.corpus)
            .field("export", &self.export)
            .field("resolver", &self.resolver)
            .field("beside", &self.beside)
            .field("state", &state)
            .finish()
    }
}

/// Two readings are equal where they declare the same entry and the load
/// decided the same thing about it. A [`Derive`] has no equality, and two
/// bound entries over one declaration derive the same export.
impl PartialEq for Live {
    fn eq(&self, other: &Self) -> bool {
        self.corpus == other.corpus
            && self.export == other.export
            && self.resolver == other.resolver
            && self.beside == other.beside
            && match (&self.state, &other.state) {
                (State::Bound(_), State::Bound(_)) => true,
                (State::Cycle(mine), State::Cycle(theirs)) => mine == theirs,
                (State::Unread(mine), State::Unread(theirs)) => mine == theirs,
                _ => false,
            }
    }
}

impl Eq for Live {}

/// What one run of the three rules found, and what it read.
#[derive(Debug, Default)]
pub struct Read {
    pub findings: Vec<Finding>,
    /// One input for each live entry, with no digest. See the module comment.
    pub inputs: Vec<Input>,
}

/// The path a live entry joins the read set under. It names the entry, the
/// corpus and the export, and it is no file of this tree.
pub fn input_path(name: &str, live: &Live) -> String {
    format!("harvests.{name}.corpus:{}#{}", live.corpus, live.export)
}

/// Run the three rules over every live entry, in declaration order.
///
/// Each bound entry is derived here, once. Nothing keeps the answer for a
/// later run, so a server that holds one load and checks twice reads the
/// sibling twice.
pub fn read(harvests: &[crate::harvest::Harvest], edges: &[Edge]) -> Read {
    let mut out = Read::default();
    for harvest in harvests {
        let Some(live) = &harvest.live else {
            continue;
        };
        let name = &harvest.name;
        out.inputs.push(Input::new(input_path(name, live), None));
        match &live.state {
            State::Cycle(corpora) => out.findings.push(cycle(name, live, corpora)),
            State::Unread(why) => out.findings.push(unread(name, live, why, false)),
            State::Bound(derive) => match derive() {
                Err(why) => out.findings.push(unread(name, live, &why, true)),
                Ok(derived) => out.findings.extend(outside(name, live, &derived, edges)),
            },
        }
    }
    out
}

fn declaration(rule: &'static str, message: String, remediation: String) -> Finding {
    Finding {
        rule,
        severity: Severity::Error,
        obligation: None,
        path: CONSUMER.to_string(),
        line: 0,
        column: 0,
        message,
        remediation,
        patch: None,
    }
}

/// `bound` says which reading failed. Where the load bound the entry from the
/// sibling's lock and the derivation then failed, the anchors into it still
/// bind, and the message says that nothing compared them with the export.
fn unread(name: &str, live: &Live, why: &str, bound: bool) -> Finding {
    let Live { corpus, export, .. } = live;
    let consequence = match bound {
        true => format!(
            "the corpus `{corpus}` did not resolve, so no anchor into it was compared with that \
             export"
        ),
        false => format!("the corpus `{corpus}` binds nothing"),
    };
    declaration(
        UNREAD,
        format!(
            "`harvests.{name}` reads the corpus `{corpus}` live through its export `{export}`, \
             and {consequence}: {why}"
        ),
        format!(
            "repair the corpus at `{corpus}` until `headwater check` over it loads, or correct \
             `harvests.{name}.corpus` and `harvests.{name}.export`, or remove the entry"
        ),
    )
}

fn cycle(name: &str, live: &Live, corpora: &[String]) -> Finding {
    let mut round: Vec<String> = Vec::new();
    for (at, corpus) in corpora.iter().enumerate() {
        let next = &corpora[(at + 1) % corpora.len()];
        round.push(format!("`{corpus}` reads `{next}`"));
    }
    declaration(
        CYCLE,
        format!(
            "`harvests.{name}` reads the corpus `{}` live, and that closes a cycle of live \
             entries: {}. A live entry reads one way, so no entry on the cycle binds",
            live.corpus,
            round.join(", and ")
        ),
        "remove one entry of the cycle, or have one corpus on it read the other through a \
         pinned export"
            .to_string(),
    )
}

/// One error for each identifier that an edge binds into this source and the
/// derived export does not carry, at the entry that names it.
fn outside(name: &str, live: &Live, derived: &Derived, edges: &[Edge]) -> Vec<Finding> {
    let Live { corpus, export, .. } = live;
    let mut out = Vec::new();
    for edge in edges {
        let Target::Anchor {
            resolver, patterns, ..
        } = &edge.target
        else {
            continue;
        };
        if resolver != &live.resolver {
            continue;
        }
        for member in patterns {
            let id = &member.pattern;
            if derived.carried.iter().any(|carried| carried == id) {
                continue;
            }
            let held = derived.held.iter().any(|held| held == id);
            let (case, remediation) = match held {
                true => (
                    format!(
                        "A document of `{corpus}` holds that identifier, and the export \
                         withholds it"
                    ),
                    format!(
                        "name a document that the export `{export}` of `{corpus}` carries, or \
                         change that export so that it carries `{id}`"
                    ),
                ),
                false => (
                    format!("No document of `{corpus}` holds that identifier"),
                    format!(
                        "write the identifier of a document that `{corpus}` holds and its \
                         export `{export}` carries"
                    ),
                ),
            };
            let (line, column) = crate::finding::at(Some(edge.span));
            out.push(Finding {
                rule: OUTSIDE,
                severity: Severity::Error,
                obligation: None,
                path: edge.source.path.clone(),
                line,
                column,
                message: format!(
                    "`{}` declares `{}: {}`, and `harvests.{name}` reads the corpus `{corpus}` \
                     through its export `{export}`, which does not carry `{id}`. {case}",
                    edge.source.name(),
                    edge.name,
                    edge.raw_target
                ),
                remediation,
                patch: None,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harvest::Harvest;

    fn entry(name: &str, state: State) -> Harvest {
        Harvest {
            name: name.to_string(),
            at: format!("services/{name}"),
            digest: None,
            unread: None,
            legacy: None,
            schemes: None,
            live: Some(Live {
                corpus: format!("services/{name}"),
                export: "public".to_string(),
                resolver: format!("live-{name}"),
                beside: None,
                state,
            }),
        }
    }

    fn empty() -> Vec<Edge> {
        Vec::new()
    }

    #[test]
    fn an_entry_that_did_not_bind_is_named_with_its_corpus_and_its_export() {
        let read = read(
            &[entry("b", State::Unread("its lock is absent".to_string()))],
            &empty(),
        );
        assert_eq!(read.findings.len(), 1);
        let found = &read.findings[0];
        assert_eq!(found.rule, UNREAD);
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(found.path, CONSUMER);
        for part in [
            "`harvests.b`",
            "`services/b`",
            "`public`",
            "its lock is absent",
        ] {
            assert!(found.message.contains(part), "{part}: {}", found.message);
        }
    }

    #[test]
    fn a_derivation_that_fails_is_the_unread_rule_and_never_a_silent_pass() {
        let derive: Derive = Arc::new(|| Err("the consumer declaration did not read".to_string()));
        let read = read(&[entry("b", State::Bound(derive))], &empty());
        assert_eq!(read.findings.len(), 1);
        assert_eq!(read.findings[0].rule, UNREAD);
        assert!(
            read.findings[0]
                .message
                .contains("the consumer declaration did not read")
                && read.findings[0].message.contains("`services/b`"),
            "{}",
            read.findings[0].message
        );
    }

    #[test]
    fn a_cycle_names_every_corpus_on_it() {
        let read = read(
            &[entry(
                "b",
                State::Cycle(vec!["services/a".to_string(), "services/b".to_string()]),
            )],
            &empty(),
        );
        assert_eq!(read.findings.len(), 1);
        assert_eq!(read.findings[0].rule, CYCLE);
        assert!(
            read.findings[0]
                .message
                .contains("`services/a` reads `services/b`, and `services/b` reads `services/a`"),
            "{}",
            read.findings[0].message
        );
    }

    #[test]
    fn a_bound_entry_is_derived_once_for_a_run_and_a_pinned_entry_never() {
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let derive: Derive = Arc::new(move || {
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(Derived {
                digest: "sha256:0".to_string(),
                carried: Vec::new(),
                held: Vec::new(),
            })
        });
        let pinned = Harvest {
            name: "repo-a".to_string(),
            at: "harvest/repo-a.json".to_string(),
            digest: None,
            unread: Some("it did not read".to_string()),
            legacy: None,
            schemes: None,
            live: None,
        };
        let read = read(&[pinned, entry("b", State::Bound(derive))], &empty());
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(read.findings.is_empty(), "{:?}", read.findings);
        assert_eq!(read.inputs.len(), 1);
        assert_eq!(read.inputs[0].path, "harvests.b.corpus:services/b#public");
        assert_eq!(read.inputs[0].digest, None);
    }

    /// A document with a blank `id` is named by its path (#2910).
    #[test]
    fn an_edge_outside_the_export_names_the_path_of_a_blank_id() {
        let derive: Derive = Arc::new(|| {
            Ok(Derived {
                digest: "sha256:0".to_string(),
                carried: Vec::new(),
                held: Vec::new(),
            })
        });
        let edge = Edge {
            source: headwater_graph::edges::Source {
                id: String::new(),
                path: "docs/a.md".to_string(),
                kind: "note".to_string(),
                kind_span: None,
            },
            name: "implements".to_string(),
            declared: "implements".to_string(),
            direction: headwater_graph::Direction::AsDeclared,
            raw_target: "B-1".to_string(),
            raw_targets: vec!["B-1".to_string()],
            target: Target::Anchor {
                anchor_kind: "b".to_string(),
                resolver: "live-b".to_string(),
                normalized: "B-1".to_string(),
                excluded_by: None,
                revision: headwater_graph::anchors::Revision::known(None),
                patterns: vec![headwater_graph::edges::PatternMember {
                    pattern: "B-1".to_string(),
                    region: None,
                    consumer: false,
                    matched: Vec::new(),
                    revision: headwater_graph::anchors::Revision::known(None),
                }],
            },
            attributes: Vec::new(),
            created_by: None,
            span: headwater_yaml::Span::default(),
        };
        let read = read(&[entry("b", State::Bound(derive))], &[edge]);
        let found: Vec<_> = (read.findings.iter())
            .filter(|finding| finding.rule == OUTSIDE)
            .collect();
        assert_eq!(found.len(), 1, "{:?}", read.findings);
        assert!(
            found[0]
                .message
                .starts_with("`docs/a.md` declares `implements: B-1`"),
            "{}",
            found[0].message
        );
    }
}
