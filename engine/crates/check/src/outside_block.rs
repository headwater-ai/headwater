// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check, generated from the relation names a taxonomy
//! declares: a relation written as a top-level front-matter key, outside the
//! block the graph reads edges from.
//!
//! [The decision register, Q4](../../../../docs/spec/decisions.md) puts every edge half
//! under one key of the front matter, `relations:` unless the taxonomy
//! configures another, and the graph reads that key and no other. So a
//! document that writes `conflicts_with: [X]` at the top level declares no
//! edge. Before this rule nothing said so: the key was a facet that no kind
//! declares, every rule passed it, and the author believed an edge was there
//! ([#1639](https://github.com/headwater-ai/headwater/issues/1639)). One trial
//! the issue cites scripted the move for 58 records by hand.
//!
//! Nothing below names a relation. The population is every declared relation
//! name and every declared inverse name, so a taxonomy that declares one more
//! relation gets one more key read and this file does not change.
//!
//! # A name that is also a facet draws no finding
//!
//! A taxonomy can declare a facet and a relation with one name. A top-level
//! key of that name is then a facet the author meant, as far as anything here
//! can tell, and a move under `relations:` would take a value away from a
//! facet that reads it. The two readings cannot be told apart without
//! judgment, so the rule reads the name as the facet and reports nothing.
//!
//! The configured key itself is never read as a relation, for the same reason
//! from the other side: it is the block.
//!
//! # Error, with a patch
//!
//! The remedy is mechanical and total: delete the top-level key and write each
//! of its entries as a half of the same name under the block. That is the one
//! correct outcome, so the finding carries a [`Patch::Relocate`], and a
//! mechanical and total remedy is an error by `CLAUDE.md`'s rule. The patch is
//! offered for a value that is an identifier or a list of identifiers. Any
//! other shape, a mapping or a list that holds one, is reported with no patch,
//! because which member is the target and which are attributes is a reading
//! the writer would have to guess.
//!
//! # An empty value is deleted
//!
//! A value of `[]`, `null`, `~` or nothing names no target, so the key
//! declared no edge and has nothing to move. The one correct outcome is the
//! deletion of the key, and the finding carries a [`Patch::Remove`]
//! ([#2353](https://github.com/headwater-ai/headwater/issues/2353)). A quoted
//! empty string and a list that holds a null are not empty: an author wrote a
//! target there and it is wrong, so each keeps the report with no patch.
//!
//! A refused patch drops every other patch of its file, so the deletion is
//! offered only where the writer can take it: in a file with a `---` block,
//! where the bare key opens its line and the value ends on it. Front matter
//! written as one flow mapping is out, because a comma can follow the value.
//!
//! The writer for the halves is
//! [`headwater_scaffold::write::splice`](../../scaffold/src/write.rs), which
//! writes under `relations:` and under no other key. So where a taxonomy
//! configures another key, the finding names that key in its remediation and
//! carries no patch: a patch that moved the key into a block the graph does
//! not read would be a second silent drop. A deletion writes nothing under
//! any block, so an empty key carries its patch there too.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::patch::Patch;
use crate::scope::{DocumentCheck, DocumentView, ExportTargets};
use crate::shape::Shape;
use headwater_graph::Declarations;
use headwater_yaml::value::{Entry, Mapping, Value};

pub const RULE: &str = "relation.key.outside_block";

/// The one block name the splice writes. See the module comment.
const SPLICED: &str = "relations";

/// The check, generated from the relation declarations.
pub struct OutsideBlock {
    /// Every declared relation name and inverse name that no facet shares, in
    /// declaration order and each once.
    names: Vec<String>,
    /// Every kind that may write a half of some declared relation: a kind
    /// under a relation's `from`, or under its `to` where the relation names
    /// an inverse. See [`OutsideBlock::instantiates`].
    writers: Vec<String>,
    /// The key the graph reads edges from.
    block: String,
}

impl OutsideBlock {
    /// The generation step, in full.
    pub fn over(declarations: &Declarations, shape: &Shape, block: &str) -> Self {
        let mut names: Vec<String> = Vec::new();
        for relation in &declarations.relations {
            for name in std::iter::once(&relation.name).chain(relation.inverse.as_ref()) {
                let facet = shape.facets.iter().any(|facet| &facet.name == name);
                if facet || name == block || names.contains(name) {
                    continue;
                }
                names.push(name.clone());
            }
        }
        let under = |kind: &str, permitted: &[String]| {
            permitted
                .iter()
                .any(|allowed| shape.descends_from(kind, allowed))
        };
        let writers = shape
            .kinds
            .iter()
            .map(|kind| kind.name.as_str())
            .filter(|kind| {
                declarations.relations.iter().any(|relation| {
                    under(kind, &relation.from)
                        || (relation.inverse.is_some() && under(kind, &relation.to))
                })
            })
            .map(str::to_string)
            .collect();
        OutsideBlock {
            names,
            writers,
            block: block.to_string(),
        }
    }

    /// The identifiers a value names, in source order, and nothing for a shape
    /// the splice cannot express as bare halves.
    fn identifiers(value: &Value) -> Option<Vec<String>> {
        let named = |value: &Value| {
            value
                .as_scalar()
                .filter(|scalar| !headwater_yaml::core_schema::as_null(scalar))
                .filter(|scalar| !scalar.text.trim().is_empty())
                .map(|scalar| scalar.text.clone())
        };
        match value {
            Value::Seq(items) => items
                .iter()
                .map(|item| named(&item.value))
                .collect::<Option<Vec<String>>>()
                .filter(|ids| !ids.is_empty()),
            other => named(other).map(|id| vec![id]),
        }
    }

    /// The text of a value that names no target, as [`Patch::Remove`] expects
    /// it, and nothing for any other value. The parser gives the text `~` to a
    /// key with no value.
    fn empty(value: &Value) -> Option<&str> {
        match value {
            Value::Seq(items) => items.is_empty().then_some("[]"),
            other => other
                .as_scalar()
                .filter(|scalar| headwater_yaml::core_schema::as_null(scalar))
                .map(|scalar| scalar.text.as_str()),
        }
    }

    /// Whether the key and its empty value are one line that the writer can
    /// cut. The parser gives a key with no value an empty span on its own line.
    fn on_one_line(entry: &Entry) -> bool {
        let key = entry.key.span;
        let bare = key.end.offset - key.start.offset == entry.key.value.len();
        key.start.col == 1 && bare && entry.value.span.end.line == key.start.line
    }

    /// The patch for one key of the population, `entry` of the front matter
    /// `facets` of `path`, where a writer can take it.
    fn patch(&self, path: &str, facets: &Mapping, entry: &Entry) -> Option<Patch> {
        let key = entry.key.value.clone();
        let path = path.to_string();
        if let Some(ids) = Self::identifiers(&entry.value.value) {
            return (self.block == SPLICED).then_some(Patch::Relocate { path, key, ids });
        }
        let expect = Self::empty(&entry.value.value)?.to_string();
        (path.ends_with(".md") && !facets.is_flow() && Self::on_one_line(entry))
            .then_some(Patch::Remove { path, key, expect })
    }
}

impl DocumentCheck for OutsideBlock {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 2;
    /// No emitter target. A JSON Schema could forbid the keys, but not move
    /// them, and the finding's patch is half of what the rule is.
    const EXPORTABLE_AS: ExportTargets = &[];

    /// A kind that may write a half of some declared relation, when any name
    /// is left to read. A kind that may write none declares no edge in any
    /// block, so this rule has nothing to say about its keys, and an instance
    /// over it would count a document as checked by a rule that had nothing to
    /// check. That is the accounting of [`crate::facet_value`], and it keeps
    /// `coverage.document_unchecked` reachable.
    ///
    /// Once a kind is in, every name is read, not only the names that kind
    /// may write. A key is a relation name whatever kind writes it, and the
    /// edge it meant is dropped either way. That the moved half is then also
    /// an endpoint defect is `relation.endpoint`'s finding.
    fn instantiates(&self, kind: &str) -> bool {
        !self.names.is_empty() && self.writers.iter().any(|writer| writer == kind)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let block = &self.block;
        let findings = view
            .facets()
            .iter()
            .filter(|entry| self.names.contains(&entry.key.value))
            .map(|entry| {
                let key = &entry.key.value;
                let ids = Self::identifiers(&entry.value.value);
                let empty = Self::empty(&entry.value.value);
                let patch = self.patch(view.path(), view.facets(), entry);
                let (line, column) = at(Some(entry.key.span));
                Finding {
                    rule: self::RULE,
                    severity: Severity::Error,
                    obligation: None,
                    path: view.path().to_string(),
                    line,
                    column,
                    message: format!(
                        "`{key}` is a relation, and it is written as a top-level key outside \
                         `{block}:`, so the graph read no edge from it"
                    ),
                    remediation: match (ids, empty) {
                        (Some(_), _) => format!(
                            "move `{key}` and its entries under `{block}:` in {}",
                            view.path()
                        ),
                        (None, Some(_)) => format!(
                            "remove `{key}` from the front matter of {}, because it names no \
                             target",
                            view.path()
                        ),
                        (None, None) => format!(
                            "write each target of `{key}` as an entry of `{key}` under \
                             `{block}:` in {}, and remove the top-level key",
                            view.path()
                        ),
                    },
                    patch,
                }
            })
            .collect();
        Outcome::failed(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(items: &[&str]) -> Value {
        let parsed = headwater_yaml::load(&format!("k: [{}]\n", items.join(", ")))
            .expect("the fixture parses");
        parsed
            .value
            .as_map()
            .and_then(|map| map.get("k"))
            .map(|value| value.value.clone())
            .expect("the key is there")
    }

    /// The shapes a value takes, and which of them the splice can carry.
    #[test]
    fn only_an_identifier_or_a_list_of_identifiers_is_movable() {
        assert_eq!(
            OutsideBlock::identifiers(&seq(&["A", "B"])),
            Some(vec!["A".to_string(), "B".to_string()])
        );
        assert_eq!(OutsideBlock::identifiers(&seq(&[])), None);
        assert_eq!(OutsideBlock::identifiers(&seq(&["{to: A}"])), None);
        assert_eq!(OutsideBlock::identifiers(&seq(&["~"])), None);
        assert_eq!(
            OutsideBlock::identifiers(&Value::Scalar(headwater_yaml::Scalar {
                text: "A".to_string(),
                style: headwater_yaml::Style::Plain,
            })),
            Some(vec!["A".to_string()])
        );
    }

    /// The values that name no target, each with the text the writer expects,
    /// and the values that only look empty.
    #[test]
    fn an_empty_list_and_each_plain_null_are_empty_and_nothing_else_is() {
        let value = |text: &str| {
            let parsed = headwater_yaml::load(&format!("k:{text}\n")).expect("the value parses");
            let map = parsed.value.as_map().expect("a mapping").clone();
            map.get("k").expect("the key is there").value.clone()
        };
        for (text, expect) in [
            ("", "~"),
            (" []", "[]"),
            (" [ ]", "[]"),
            (" ~", "~"),
            (" null", "null"),
            (" Null", "Null"),
            (" NULL", "NULL"),
            (" # why", "~"),
        ] {
            assert_eq!(OutsideBlock::empty(&value(text)), Some(expect), "k:{text}");
            assert_eq!(OutsideBlock::identifiers(&value(text)), None, "k:{text}");
        }
        for text in [
            " \"\"",
            " ''",
            " \"null\"",
            " [null]",
            " [~]",
            " [\"\"]",
            " [[]]",
            " {}",
            " A",
            " [A]",
        ] {
            assert_eq!(OutsideBlock::empty(&value(text)), None, "k:{text}");
        }
    }

    /// Which patch a key gets, by the block the taxonomy configures, by the
    /// file and by the shape of the line. The writer of a deletion refuses a
    /// file with no `---` block and a key that is not bare at the start of its
    /// line, and a refusal drops every patch of the file, so neither is
    /// offered one.
    #[test]
    fn a_deletion_is_offered_only_where_the_writer_can_take_it() {
        let offered = |block: &str, path: &str, source: &str| {
            let check = OutsideBlock::over(&Declarations::default(), &Shape::default(), block);
            let parsed = headwater_yaml::load(source).expect("the source parses");
            let map = parsed.value.as_map().expect("a mapping").clone();
            check.patch(
                path,
                &map,
                map.entry("supersedes").expect("the key is there"),
            )
        };
        let removal = |expect: &str| {
            Some(Patch::Remove {
                path: "a.md".to_string(),
                key: "supersedes".to_string(),
                expect: expect.to_string(),
            })
        };
        for block in ["relations", "edges"] {
            for (source, expect) in [
                ("id: A\nsupersedes: []\n", "[]"),
                ("id: A\nsupersedes:\n\n# why\nstatus: x\n", "~"),
                ("id: A\nsupersedes: null\n", "null"),
            ] {
                assert_eq!(offered(block, "a.md", source), removal(expect), "{source}");
                assert_eq!(offered(block, "a.feature", source), None, "{source}");
            }
            for source in [
                "  id: A\n  supersedes: []\n",
                "{supersedes: []}\n",
                "{\nsupersedes: [],\nid: A\n}\n",
                "{\nsupersedes: []\n}\n",
                "\"supersedes\": []\n",
                "supersedes: [\n  ]\n",
                "supersedes:\n  null\n",
                "supersedes: [~]\n",
            ] {
                assert_eq!(offered(block, "a.md", source), None, "{source}");
            }
        }
        // The splice writes under `relations:` alone, so a move is offered
        // there and under no other block.
        let moved = Some(Patch::Relocate {
            path: "a.md".to_string(),
            key: "supersedes".to_string(),
            ids: vec!["A".to_string()],
        });
        assert_eq!(offered("relations", "a.md", "supersedes: [A]\n"), moved);
        assert_eq!(offered("edges", "a.md", "supersedes: [A]\n"), None);
    }

    /// The population is every relation name and inverse name, minus a name a
    /// facet shares and minus the block's own key, each once, and the kinds
    /// it instantiates over are the kinds that may write a half.
    #[test]
    fn a_name_that_a_facet_shares_is_not_in_the_population() {
        let source = "\
facets:
  conflicts_with: {type: string}
  status: {type: string}
kinds:
  note: {}
  record: {}
  page: {}
relations:
  conflicts_with: {from: [note], to: [note]}
  supersedes: {from: [note], to: [note], inverse: superseded_by}
  edges: {from: [note], to: [note]}
  cites: {from: [note], to: [record], inverse: supersedes}
  points: {from: [note], to: [page]}
";
        let root = headwater_yaml::load(source)
            .expect("the taxonomy loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone();
        let declarations = Declarations::read(&root).expect("the declarations read");
        let shape = Shape::read(&root).expect("the shape reads");
        let check = OutsideBlock::over(&declarations, &shape, "edges");
        assert_eq!(
            check.names,
            vec!["supersedes", "superseded_by", "cites", "points"]
        );
        // A source kind writes, a target kind writes where an inverse is
        // declared, and a kind that is only a target of a relation with no
        // inverse writes no half anywhere.
        assert!(check.instantiates("note"));
        assert!(check.instantiates("record"));
        assert!(!check.instantiates("page"));
        let none = OutsideBlock::over(&Declarations::default(), &shape, "relations");
        assert!(!none.instantiates("note"));
    }
}
