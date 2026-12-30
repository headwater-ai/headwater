// SPDX-License-Identifier: Apache-2.0
//! Reading a document: spanned front matter, and a CommonMark body scan.
//!
//! A document is a Markdown file that opens with a `---` block of facets.
//! Nothing here decides what a facet *means*. Kind resolution, required facets
//! and the relations that become edges are all the taxonomy's business, and the
//! taxonomy is a later milestone. This crate answers one question: what did the
//! author write, and where.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) names
//! the parser a correctness root, and the failure it names is a silent pass
//! rather than a crash: a mis-parsed heading lets a section contract hold with
//! no finding anywhere. That is why the body is a real CommonMark parse rather
//! than a scan by regular expression, and why every span is a fixture.
//!
//! # Two sources, one dialect
//!
//! Front matter is YAML, so it loads through [`headwater_yaml`] rather than
//! through a second tree builder. Every Q2 ruling holds here for the reason it
//! was made, with a single exception that the loader takes as a parameter:
//! empty front matter is an untyped document rather than an unreadable file.
//! See [`headwater_yaml::Options`].
//!
//! # Example
//!
//! ```
//! let doc = headwater_doc::parse("---\nkind: decision\n---\n\n# Title\n").unwrap();
//! assert_eq!(doc.facets.get("kind").unwrap().as_scalar().unwrap().text, "decision");
//! assert_eq!(doc.body.headings().next().unwrap().text(), "Title");
//! ```

pub mod address;
pub mod body;
pub mod comment;
pub mod error;
pub mod lines;
pub mod relink;
pub mod sentences;
pub mod split;

pub use body::{Block, BlockKind, Body, ExplicitId, Link, LinkForm, Ownership, Run};
pub use comment::{parse_commented, parse_commented_shared, CommentStyle};
pub use error::{ParseError, Reason};
pub use headwater_yaml::{Mapping, Position, Span, Spanned, Value};
pub use sentences::{names_an_address, Sentence};

use std::ops::Range;
use std::sync::{Arc, OnceLock};

/// The source a census shares with the document it parsed.
///
/// It is `Arc<String>` and not the `Arc<str>` that `clippy::rc_buffer` asks
/// for, because the census owns a `String` and `Arc::new` moves it, where
/// `Arc::<str>::from` copies it. That copy would be one more pass over every
/// byte of the corpus on every verb (#2226). The lint reads a field or a
/// signature that names `Arc<String>`, and not this alias, so the private
/// signatures below name the alias and this comment is the exception's reason.
type Shared = Arc<String>;

/// A parsed document.
#[derive(Clone, Debug)]
pub struct Document {
    /// The front matter, as declared. A facet the author did not write is
    /// absent here rather than defaulted, because a default is a taxonomy
    /// decision and this crate has no taxonomy.
    pub facets: Mapping,
    /// The whole front-matter block, both fences included. This is the span a
    /// finding about a *missing* facet points at, since a missing key has no
    /// span of its own.
    pub block: Span,
    pub body: Body,
    /// See [`Document::body_digest`].
    body_digest: BodyDigest,
}

impl Document {
    /// The digest of the body after `headwater_hash::normalized`, the front
    /// matter excluded. Two versions of a document whose bodies differ only in
    /// white space, or that differ only in front matter, carry one value, so a
    /// rule that asks whether the text a reader reads moved compares this and
    /// never the spans of [`Document::body`], which move with the block
    /// (#2020).
    ///
    /// It is computed on the first call and held after it (#2226). One rule
    /// reads it, for a changed document that declares a stamped edge, so a
    /// parse that took it for every document hashed every body of the corpus
    /// a second time for nothing.
    pub fn body_digest(&self) -> &str {
        self.body_digest.get()
    }

    /// Whether [`Document::body_digest`] has been computed. A run that asks
    /// for no digest leaves this `false`, and that is what the test of #2226
    /// reads.
    pub fn body_digest_computed(&self) -> bool {
        self.body_digest.is_computed()
    }

    /// The body digest not yet computed, for a reader that hands it on to a
    /// rule that may not ask for it.
    pub fn lazy_body_digest(&self) -> &BodyDigest {
        &self.body_digest
    }

    /// The body as the parse read it, and the byte offset in the file at
    /// which it opens, so a span of [`Document::body`] covers
    /// `span.start.offset - opens .. span.end.offset - opens` of it.
    ///
    /// The bytes are the ones this parse read and the digest is over, never a
    /// second read of the file, which could differ from what was parsed. An
    /// `agent_rules` projection copies a section of a source from here
    /// (HW-DR-0174). `None` only where the digest was stated and not parsed,
    /// which no parse does.
    pub fn body_source(&self) -> Option<(&str, usize)> {
        self.body_digest.text()
    }
}

/// The digest of a body, computed when a reader first asks for it.
///
/// It holds the text the digest is over rather than a path, because the
/// census reads each file once ([`Document`] is what it parsed), and a digest
/// taken from a second read could be of a different file. Where the parse was
/// handed a shared source, this holds that source and a range of it, so the
/// text is not copied. The value is the one the eager form held:
/// `headwater_hash::digest` over `headwater_hash::normalized` of the body.
#[derive(Clone)]
pub struct BodyDigest {
    /// The text the digest is over, and nothing where the digest was known
    /// when this value was made.
    text: Option<(Shared, Range<usize>)>,
    /// The byte offset in the file of the first byte of `text`.
    opens: usize,
    value: OnceLock<String>,
}

impl BodyDigest {
    /// A digest over `range` of `source`, not yet computed.
    fn over(source: Shared, range: Range<usize>, opens: usize) -> BodyDigest {
        BodyDigest {
            text: Some((source, range)),
            opens,
            value: OnceLock::new(),
        }
    }

    /// The text the digest is over and its offset in the file, `None` for a
    /// digest that was known.
    fn text(&self) -> Option<(&str, usize)> {
        self.text
            .as_ref()
            .map(|(source, range)| (&source[range.clone()], self.opens))
    }

    /// A digest already known, for a reader that holds one and no document,
    /// such as a test that states a prior version by its digest alone.
    pub fn known(digest: impl Into<String>) -> BodyDigest {
        BodyDigest {
            text: None,
            opens: 0,
            value: OnceLock::from(digest.into()),
        }
    }

    /// The digest, computed on the first call.
    pub fn get(&self) -> &str {
        self.value.get_or_init(|| match &self.text {
            Some((source, range)) => body_digest(&source[range.clone()]),
            // Unreachable: a value made without text is made with its digest.
            None => String::new(),
        })
    }

    /// Whether [`BodyDigest::get`] has computed the digest, or it was known.
    pub fn is_computed(&self) -> bool {
        self.value.get().is_some()
    }
}

/// Two digests are equal when their values are, so comparing two computes both.
impl PartialEq for BodyDigest {
    fn eq(&self, other: &BodyDigest) -> bool {
        self.get() == other.get()
    }
}

impl Eq for BodyDigest {}

/// It prints no digest, because printing one would compute it, and a debug
/// print that changed what a run had computed would be a second reader.
impl std::fmt::Debug for BodyDigest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BodyDigest").finish_non_exhaustive()
    }
}

/// The digest [`Document::body_digest`] returns for a body.
fn body_digest(body: &str) -> String {
    headwater_hash::digest(&headwater_hash::normalized(body.as_bytes()))
}

/// The text a body digest will be taken over: a range of the shared source
/// where the caller handed one, and a copy of the body where it handed a
/// borrowed string.
fn text_of(source: &str, shared: Option<&Shared>, body_offset: usize) -> BodyDigest {
    match shared {
        Some(whole) => {
            debug_assert!(
                std::ptr::eq(whole.as_str(), source),
                "the shared source is the parsed one"
            );
            BodyDigest::over(Arc::clone(whole), body_offset..source.len(), body_offset)
        }
        None => {
            let body = source[body_offset..].to_string();
            let len = body.len();
            BodyDigest::over(Arc::new(body), 0..len, body_offset)
        }
    }
}

/// The front-matter block that states what stands behind a document.
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed):
/// "The provenance block is the exception, and its shape belongs to the
/// engine." So the two names below are this crate's, like the split of front
/// matter from body, and no taxonomy declares either.
pub const PROVENANCE: &str = "provenance";

/// The member of that block that states what stands behind the document.
pub const WARRANT: &str = "warrant";

/// The member of that block that states what kind of evidence the document
/// rests on. [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s three honest states are `evidenced`, `reconstructed` and
/// `unevidenced`, and the block that carries them is the engine's on the same
/// terms as the warrant beside it.
pub const EVIDENCE_BASIS: &str = "evidence_basis";

/// The warrant this engine derives for a file it wrote itself.
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires):
/// "The engine derives `regenerated` from the marker, and never from a
/// declaration. A generated file that declares no front matter has no block in
/// which to state a warrant. A generated document that declares an identity has
/// one, and a declared warrant there would be a fact that a hand edit can
/// falsify."
///
/// The value is spelled here, beside the reader that answers with it, and
/// `headwater_audit::DERIVED` names this constant rather than repeating the
/// word. One spelling, for the reason [`warrant`] has one reader.
pub const REGENERATED: &str = "regenerated";

/// The warrant of a document a person read and named themselves on.
pub const ACCEPTED: &str = "accepted";

/// The warrant of a document that nobody accepted, whoever wrote it.
pub const ASSERTED: &str = "asserted";

/// The closed warrant set of [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires),
/// in the order that document's table lists it.
///
/// One spelling for the engine. `headwater_check::warrant` reports a value
/// outside it, `headwater_check::basis` and `headwater_query` read a value
/// outside it as no acceptance, and `headwater_audit::WARRANTS` names this
/// constant rather than repeating the four words. No taxonomy extends the set,
/// because the provenance block is the engine's.
pub const WARRANTS: [&str; 4] = [ACCEPTED, REGENERATED, "transcribed", ASSERTED];

/// The member of the provenance block that names who accepted the document.
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s table pairs it with the warrant: `accepted` requires it, and the
/// other three values forbid it.
pub const ACCEPTED_BY: &str = "accepted_by";

/// The member of the provenance block that states who drafted the document:
/// `human`, `agent` or `mixed`.
pub const AGENCY: &str = "agency";

/// The member of the provenance block that names each person or agent that
/// drafted the document.
pub const DRAFTED_BY: &str = "drafted_by";

/// The member of the provenance block that states what the drafting did.
pub const ACTIVITY: &str = "activity";

/// The member of the provenance block that names the sources of a
/// reconstructed document.
pub const RECONSTRUCTED_FROM: &str = "reconstructed_from";

/// The closed member set of the provenance block, in the order that
/// [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed)
/// lists it.
///
/// One spelling for the engine. `headwater_check::provenance_shape` reports a
/// member outside it. No taxonomy extends the set, because the provenance
/// block is the engine's.
pub const PROVENANCE_MEMBERS: [&str; 7] = [
    WARRANT,
    AGENCY,
    DRAFTED_BY,
    ACTIVITY,
    ACCEPTED_BY,
    EVIDENCE_BASIS,
    RECONSTRUCTED_FROM,
];

/// The members of the provenance block that name people or agents, and so
/// take a sequence of scalars as well as one scalar. Every other member takes
/// a scalar.
pub const PROVENANCE_LISTS: [&str; 2] = [DRAFTED_BY, ACCEPTED_BY];

/// Whether a warrant is one of [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s four values, exactly as written.
///
/// Case counts. `Accepted` is not `accepted`, for the reason a misspelling is
/// not: a reader that folded the case would be guessing what the author meant.
pub fn is_warrant(value: &str) -> bool {
    WARRANTS.contains(&value)
}

/// The provenance block of a document's front matter, when it wrote one as a
/// mapping.
///
/// A check that anchors a finding at a member of the block reads the member's
/// span here. The two readers above answer with the value alone.
pub fn provenance(facets: &Mapping) -> Option<&Mapping> {
    facets.get(PROVENANCE).and_then(|node| node.value.as_map())
}

/// What stands behind a document, from the provenance block of its front
/// matter.
///
/// One reader, because two would be two answers to a question that decides
/// whether a pointer states a warrant out loud and whether a corpus has a
/// population to promote from.
///
/// **A caller that also knows whether this engine wrote the file wants
/// [`warrant_of`] instead.** This function answers what an author declared, and
/// a generated document declares nothing here by design, so `None` from this
/// function is an absence of a declaration rather than an absence of a warrant.
///
/// `warrant:` with no value is an absence too. The core schema reads it as
/// null, and the parser hands it back as the scalar `~`, so a reader that took
/// the text would find a fifth value that nobody wrote. Every reader of the
/// warrant comes through here, so the two rules of `headwater_check::warrant`,
/// `warrant.evidence.unsupported` and the query pointer all read it as absent.
pub fn warrant(facets: &Mapping) -> Option<&str> {
    facets
        .get(PROVENANCE)
        .and_then(|node| node.value.as_map())
        .and_then(|map| map.get(WARRANT))
        .and_then(|node| node.value.as_scalar())
        .filter(|scalar| !headwater_yaml::core_schema::as_null(scalar))
        .map(|scalar| scalar.text.as_str())
}

/// What stands behind a document, for a caller that has the census row as well
/// as the front matter.
///
/// `generated` is the census's answer and never a reading of the front matter
/// here: `headwater_census::census::Outcome::Generated` is the one predicate
/// over the marker, and a second reader of `headwater:generated` in this crate
/// is how the census and its caller would come to disagree about which files
/// this engine wrote.
///
/// The derivation wins over a declaration, and that is the ruling rather than a
/// precedence this function invented. [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) derives the value from the marker
/// "and never from a declaration", so a generated document that also wrote a
/// warrant into a provenance block wrote a fact a hand edit can falsify, and
/// reading it would be reading the falsifiable half.
///
/// A caller with no census row in hand calls [`warrant`] and gets the declared
/// half, which is the same answer this function gives for a file the engine did
/// not write.
pub fn warrant_of(facets: &Mapping, generated: bool) -> Option<&str> {
    match generated {
        true => Some(REGENERATED),
        false => warrant(facets),
    }
}

/// What kind of evidence a document claims to rest on, from the same block.
///
/// One reader, for the reason [`warrant`] has one. The value comes back as
/// written, including the unfilled template placeholder that three bundles of
/// the base package ship: a document that still carries
/// `"{{evidenced | reconstructed | unevidenced}}"` has chosen nothing, and a
/// reader that split the string would read a choice into it.
pub fn evidence_basis(facets: &Mapping) -> Option<&str> {
    member(facets, EVIDENCE_BASIS)
}

/// One scalar member of the provenance block, as written.
fn member<'a>(facets: &'a Mapping, name: &str) -> Option<&'a str> {
    facets
        .get(PROVENANCE)
        .and_then(|node| node.value.as_map())
        .and_then(|map| map.get(name))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
}

/// Parse a document.
///
/// The errors come back in source order, and the list is empty only when the
/// result is `Ok`. A document that cannot be split reports one error, because
/// there is nothing after that point to say anything about.
pub fn parse(source: &str) -> Result<Document, Vec<ParseError>> {
    parse_with(source, None)
}

/// [`parse`] over a source the caller shares with the document, so that the
/// text [`Document::body_digest`] is taken over is that source and not a copy
/// of its body. The census reads every file of the corpus, and a copy of each
/// body would be a second copy of the corpus in memory (#2226).
pub fn parse_shared(source: &Arc<String>) -> Result<Document, Vec<ParseError>> {
    parse_with(source, Some(source))
}

fn parse_with(source: &str, shared: Option<&Shared>) -> Result<Document, Vec<ParseError>> {
    let split = split::split(source).map_err(|error| vec![error])?;

    let loaded = headwater_yaml::load_with(
        split.front_matter,
        headwater_yaml::Options::front_matter(split.front_matter_origin),
    );
    let root = match loaded {
        Ok(root) => root,
        Err(errors) => return Err(errors.into_iter().map(ParseError::from).collect()),
    };

    let facets = match root.value {
        Value::Map(map) => map,
        // The loader deliberately does not require a mapping: it knows the
        // dialect and nothing about the meaning. A facet has a name, so a
        // document does require one, and the requirement lives here.
        other => {
            return Err(vec![ParseError::new(
                Reason::NotAMapping(other.kind_name()),
                root.span,
            )])
        }
    };

    Ok(Document {
        facets,
        block: split.block,
        body: body::scan(source, split.body, split.body_offset),
        body_digest: text_of(source, shared, split.body_offset),
    })
}

/// Parse a file that may carry no front matter at all.
///
/// A file with no block is a document with an empty mapping and a body that
/// starts at the first byte. Every other error is the error [`parse`] reports.
///
/// This is for prose that no kind binds, which owes no facets: a path a
/// language regime lists outside the corpus root
/// ([HW-DR-0084](../../../../docs/decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md)),
/// and the read-back `check --fix` makes of a patch to one. The census keeps
/// using [`parse`], because under the corpus root a file with no block is an
/// untyped document and that distinction is the one it exists to keep.
pub fn parse_prose(source: &str) -> Result<Document, Vec<ParseError>> {
    parse_prose_with(source, None)
}

/// [`parse_prose`] over a shared source, for the reason [`parse_shared`] has.
pub fn parse_prose_shared(source: &Arc<String>) -> Result<Document, Vec<ParseError>> {
    parse_prose_with(source, Some(source))
}

fn parse_prose_with(source: &str, shared: Option<&Shared>) -> Result<Document, Vec<ParseError>> {
    match parse_with(source, shared) {
        Err(errors)
            if errors
                .iter()
                .any(|error| error.reason == Reason::NoFrontMatter) =>
        {
            Ok(Document {
                facets: Mapping::default(),
                block: Span::default(),
                body: body::scan(source, source, 0),
                body_digest: text_of(source, shared, 0),
            })
        }
        parsed => parsed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A parse computes no body digest, the first read computes it, and a
    /// parse over a shared source reads the same value as one over a borrowed
    /// string, with and without front matter (#2226).
    #[test]
    fn the_body_digest_is_computed_on_the_first_read_and_not_at_parse() {
        let source = "---\nid: X\n---\n\n# X\n\nA sentence.\n";
        let eager = body_digest("\n# X\n\nA sentence.\n");
        let borrowed = parse(source).expect("parses");
        let shared = parse_shared(&Arc::new(source.to_string())).expect("parses");
        assert!(!borrowed.body_digest_computed() && !shared.body_digest_computed());
        assert_eq!(borrowed.body_digest(), eager);
        assert_eq!(shared.body_digest(), eager);
        assert!(borrowed.body_digest_computed() && shared.body_digest_computed());
        let bare = "# X\n\nA sentence.\n";
        let prose = parse_prose_shared(&Arc::new(bare.to_string())).expect("parses");
        assert!(!prose.body_digest_computed());
        assert_eq!(prose.body_digest(), body_digest(bare));
        assert_eq!(
            parse_prose(bare).expect("parses").body_digest(),
            body_digest(bare)
        );
    }

    /// The body digest moves with the text of the body and with nothing else:
    /// not with the front matter, and not with white space a reader cannot see
    /// (#2020).
    #[test]
    fn the_body_digest_moves_with_the_body_text_alone() {
        let digest = |source: &str| parse(source).expect("parses").body_digest().to_string();
        let base = digest("---\nid: X\nsummary: one\n---\n\n# X\n\nA sentence.\n");
        let front = digest("---\nid: X\nsummary: two\nextra: 3\n---\n\n# X\n\nA sentence.\n");
        let blank = digest("---\nid: X\nsummary: one\n---\n\n# X  \n\n\nA sentence.\t\r\n\n");
        let edited = digest("---\nid: X\nsummary: one\n---\n\n# X\n\nAnother sentence.\n");
        assert_eq!(base, front, "a front-matter edit moved the body digest");
        assert_eq!(base, blank, "a white-space edit moved the body digest");
        assert_ne!(base, edited, "a body edit left the body digest");
        let prose = parse_prose("# X\n\nA sentence.\n").expect("parses");
        assert_eq!(
            prose.body_digest(),
            base,
            "a file with no block hashes its whole source"
        );
    }

    /// `warrant:` with no value, and its two written spellings of null, are
    /// an absence. A quoted `"~"` is text somebody wrote, and it is read.
    #[test]
    fn a_warrant_key_with_no_value_is_no_warrant() {
        for written in ["warrant:", "warrant: ~", "warrant: null"] {
            let source = format!("---\nid: X\nprovenance:\n  {written}\n---\n\n# X\n");
            let document = parse(&source).expect("parses");
            assert_eq!(warrant(&document.facets), None, "{written}");
        }
        let source = "---\nid: X\nprovenance:\n  warrant: \"~\"\n---\n\n# X\n";
        let document = parse(source).expect("parses");
        assert_eq!(warrant(&document.facets), Some("~"));
    }

    #[test]
    fn a_file_with_no_front_matter_is_prose_with_an_empty_mapping() {
        let source = "# Title\n\nThis file doesn't open with a block.\n";
        let document = parse_prose(source).expect("parses as prose");
        assert!(document.facets.is_empty());
        let sentence = document
            .body
            .sentences()
            .into_iter()
            .find(|sentence| sentence.text.contains("doesn't"))
            .expect("the sentence");
        assert_eq!(sentence.span.start.line, 3);
        assert!(parse(source).is_err(), "the census reading is unchanged");
    }

    const DOC: &str = "\
---
id: HW-SPEC-check-layer
sequence: 12
---

# What a check is

A check reads one [scope](02-taxonomy-model.md#scope) — and no more.

> Boundary objects are both plastic enough to adapt to local needs.

    # not a heading

| Crate | Milestone |
|---|---|
| `headwater-yaml` | M1 |
";

    #[test]
    fn front_matter_spans_are_file_coordinates() {
        let doc = parse(DOC).expect("parses");
        let span = doc.facets.key_span("sequence").expect("the sequence key");
        assert_eq!((span.start.line, span.start.col), (3, 1));
        assert_eq!(&DOC[span.start.offset..span.end.offset], "sequence");
        assert_eq!(doc.block.start.line, 1);
        assert_eq!(doc.block.end.line, 4);
    }

    #[test]
    fn a_heading_inside_an_indented_code_block_is_not_a_heading() {
        // The whole argument for a parse over a regular expression, in one
        // fixture. `# not a heading` is indented four spaces, so it is code.
        let doc = parse(DOC).expect("parses");
        let headings: Vec<String> = doc.body.headings().map(|h| h.text()).collect();
        assert_eq!(headings, vec!["What a check is"]);
        assert_eq!(doc.body.headings().next().unwrap().level(), Some(1));
    }

    #[test]
    fn a_block_quote_is_another_authors_prose() {
        let doc = parse(DOC).expect("parses");
        let quoted: Vec<String> = doc
            .body
            .blocks
            .iter()
            .filter(|b| b.quote_depth > 0)
            .map(|b| b.text())
            .collect();
        assert_eq!(quoted.len(), 1);
        assert!(quoted[0].starts_with("Boundary objects"));
        assert!(doc.body.authored().all(|b| b.quote_depth == 0));
    }

    #[test]
    fn a_link_keeps_its_destination_its_text_and_its_span() {
        let doc = parse(DOC).expect("parses");
        assert_eq!(doc.body.links.len(), 1);
        let link = &doc.body.links[0];
        assert_eq!(link.destination, "02-taxonomy-model.md#scope");
        assert_eq!(link.text, "scope");
        assert_eq!(link.form, LinkForm::Inline);
        assert_eq!(
            &DOC[link.span.start.offset..link.span.end.offset],
            "[scope](02-taxonomy-model.md#scope)"
        );
    }

    #[test]
    fn a_table_is_cells_rather_than_a_paragraph_of_pipes() {
        let doc = parse(DOC).expect("parses");
        let cells: Vec<String> = doc
            .body
            .blocks
            .iter()
            .filter(|b| b.kind == BlockKind::TableCell)
            .map(|b| b.text())
            .collect();
        assert_eq!(cells, vec!["Crate", "Milestone", "headwater-yaml", "M1"]);
    }

    #[test]
    fn an_inline_code_span_is_not_prose() {
        let doc = parse(DOC).expect("parses");
        let code: Vec<&str> = doc
            .body
            .blocks
            .iter()
            .flat_map(|b| &b.runs)
            .filter(|r| r.ownership == Ownership::Code)
            .map(|r| r.text.as_str())
            .collect();
        assert!(code.contains(&"headwater-yaml"), "{code:?}");
        assert!(code.contains(&"# not a heading\n"), "{code:?}");
    }

    #[test]
    fn a_soft_break_reads_as_a_space() {
        let doc = parse("---\nid: x\n---\n\nOne line\nand the next.\n").expect("parses");
        assert_eq!(doc.body.blocks[0].text(), "One line and the next.");
    }

    #[test]
    fn every_span_slices_the_source_it_came_from() {
        // The property that no single fixture proves and every consumer
        // assumes. A byte offset that is really a character index passes every
        // ASCII test and cuts an em dash in half here.
        let doc = parse(DOC).expect("parses");
        for block in &doc.body.blocks {
            assert!(
                block.span.slice(DOC).is_some(),
                "block span does not lie in the source: {:?}",
                block.span
            );
            for run in &block.runs {
                assert!(
                    run.span.slice(DOC).is_some(),
                    "run span does not lie in the source: {:?}",
                    run.span
                );
            }
        }
    }

    #[test]
    fn empty_front_matter_is_a_document_with_no_facets() {
        let doc = parse("---\n---\n\n# Title\n").expect("parses");
        assert!(doc.facets.is_empty());
        assert_eq!(doc.body.headings().count(), 1);
    }

    #[test]
    fn front_matter_that_is_not_a_mapping_is_refused() {
        let errors = parse("---\n- one\n- two\n---\n\nBody.\n").expect_err("refused");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].reason, Reason::NotAMapping("a sequence"));
    }

    #[test]
    fn a_duplicate_facet_is_refused_at_the_line_that_repeats_it() {
        let errors = parse("---\nid: a\nkind: x\nid: b\n---\n\nBody.\n").expect_err("refused");
        assert_eq!(errors[0].span.start.line, 4);
        assert!(
            errors[0].to_string().contains("first declared at 2:1"),
            "{}",
            errors[0]
        );
    }

    /// A byte order mark at byte 0 of a file with no front matter is not
    /// content, so the block on line 1 is read as that block and not as a
    /// paragraph that starts with U+FEFF (#2441). Before the fix a fence on
    /// line 1 was read as prose and its closing fence opened a code block that
    /// ran to the end of the file. Lines are compared and not offsets, because
    /// the marked file is three bytes longer; each span still slices the file.
    #[test]
    fn a_byte_order_mark_does_not_hide_the_first_block_of_an_untyped_file() {
        let shape = |source: &str| -> Vec<(BlockKind, String, usize, usize)> {
            let document = parse_prose(source).expect("parses");
            document
                .body
                .blocks
                .iter()
                .map(|block| {
                    (
                        block.kind,
                        block.text(),
                        block.span.start.line,
                        block.span.end.line,
                    )
                })
                .collect()
        };
        for bare in [
            "```rust\nlet x = 1;\n```\n\n# Title\n\nDon't.\n",
            "# Title\n\nDon't.\n",
            "- item\n\n> quoted\n",
        ] {
            let marked = format!("\u{feff}{bare}");
            assert_eq!(
                shape(&marked),
                shape(bare),
                "the mark moved the blocks of {bare:?}"
            );
        }
        let marked = "\u{feff}```rust\nlet x = 1;\n```\n\n# Title\n\nDon't.\n";
        let blocks = shape(marked);
        assert_eq!(blocks[0].0, BlockKind::Code, "{blocks:?}");
        assert_eq!((blocks[0].2, blocks[0].3), (1, 3), "{blocks:?}");
        assert_eq!(
            blocks[1],
            (BlockKind::Heading(1), "Title".to_string(), 5, 6)
        );
        assert_eq!(blocks[2].0, BlockKind::Paragraph, "{blocks:?}");
        assert_eq!(blocks.len(), 3, "{blocks:?}");
        // The spans are in file coordinates: the code block slices from its
        // fence, not from the mark, and the heading from its `#`.
        let document = parse_prose(marked).expect("parses");
        let first = &document.body.blocks[0];
        assert!(
            first
                .span
                .slice(marked)
                .is_some_and(|text| text.starts_with("```")),
            "{:?}",
            first.span.slice(marked)
        );
        let heading = &document.body.blocks[1];
        assert_eq!(heading.span.slice(marked).map(|text| &text[..1]), Some("#"));
        // A mark that is not at byte 0 is a zero-width no-break space, which
        // is content, so it stays in the text.
        let inner = shape("A\u{feff}b.\n");
        assert_eq!(inner[0].1, "A\u{feff}b.");
        // One mark is skipped and no more: a second one is content.
        let twice = shape("\u{feff}\u{feff}A b.\n");
        assert_eq!(twice[0].1, "\u{feff}A b.");
        // The body of a typed file starts after the front matter, so a U+FEFF
        // that opens it is content too.
        let typed = parse("---\nid: X\n---\n\u{feff}A b.\n").expect("parses");
        assert_eq!(typed.body.blocks[0].text(), "\u{feff}A b.");
    }
}
