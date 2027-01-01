// SPDX-License-Identifier: Apache-2.0
//! Intent-time routing: a task description to a ranked set of pointers.
//!
//! [AI integration](../../../../docs/spec/ai-integration.md#intent-time-routing):
//! "Routing matches the **declared purpose** of each kind against the intent of
//! the task before it matches any text… Lexical ranking then orders results
//! *within* the matched purpose, and derived reading precedence breaks ties."
//! Those three steps are the three sections of this file, in that order.
//!
//! # Why the matched purposes take turns at the budget
//!
//! [HW-DR-0070](../../../../docs/decisions/0070-the-matched-purposes-take-turns-at-a-route-budget-and-each-pointer-states-what-reached-it.md)
//! amends the second step. A total order on the purpose score let the purpose
//! that scored highest take every slot while it had candidates. On this
//! repository's own corpus that put the answering specification part past
//! 100th, behind a hundred obligation records. So the order within a purpose
//! is the same as before, and the budget is filled in turns: each matched
//! purpose offers its best remaining candidate, highest purpose score first,
//! and inside one purpose the kinds that serve it take turns the same way. The
//! first pointer is still the best candidate of the best purpose.
//!
//! # Why a purpose is matched on the terms that separate it
//!
//! [AI integration](../../../../docs/spec/ai-integration.md) grades a cue "against the alternatives that it competes with at the
//! moment a reader reads it", and that rule is the whole of the weighting here.
//! A task term that appears in the declaration of *every* purpose separates
//! none of them, so it scores nothing. What is left is the terms that pick one
//! purpose out of the set, which is what a reader is doing when they ask.
//!
//! One corpus is the exception, and it is the corpus that declares a single
//! purpose. There is no alternative to separate it from, so every term counts.
//! A rule that scored nothing there would make a one-purpose taxonomy route to
//! silence for every task, which is a report about this function rather than
//! about the corpus.
//!
//! # Why the gate is a term that reaches the document
//!
//! [AI integration](../../../../docs/spec/ai-integration.md): "Routing is **confidence-gated and fails open**: below the threshold
//! it says nothing. A wrong pointer costs more than a missing one, because an
//! agent will follow it." The threshold here is stated rather than tuned: a
//! pointer is offered only where a term of the task reaches the document as
//! well as its purpose. A task that matched `rationale` and nothing else would
//! otherwise offer every decision in the corpus, ordered by a tie-break, and an
//! agent would open the first.
//!
//! A function word of English is not such a term for a document under an
//! English language regime (#2984). [`FUNCTION_WORDS`] is the list, and
//! [HW-DR-0208](../../../../docs/decisions/0208-route-reads-a-built-in-list-of-english-function-words-for-a-document-under-an-english-language-regime.md)
//! rules why the engine holds one. `on` can be in one document of two, or in
//! forty of seven hundred, and the count calls it distinctive in both. It says
//! nothing about what a document is about in either.
//!
//! # What a route reads, and what it does not
//!
//! [AI integration](../../../../docs/spec/ai-integration.md) fixes the read set: "a deterministic projection over the graph —
//! summaries, facets, relations, and code-path anchors — not a semantic
//! search." So the lexical step reads the summary, the facet values, the path,
//! and the anchors this document's edges reach. It never opens the body. A
//! route that ranked on prose would be a search engine with a taxonomy beside
//! it, and the ranking would move on every paragraph anybody edited.

use crate::{terms, Document, Pointer, Surface};
use headwater_check::paint::{dim, paint, visible, ColorMode, Role};
use headwater_graph::declarations::Governs;
use headwater_graph::{Edge, Target};
use std::collections::{HashMap, HashSet};

/// How much of a route a ranking may fill, which [AI integration](../../../../docs/spec/ai-integration.md) calls a budget.
///
/// It bounds the ranked offer and nothing else. A document that declares
/// `governs` over a path the task named was named rather than ranked, so it is
/// carried whatever this says, and [`Route::withheld`] reports what the bound
/// removed.
///
/// The default is five. The number is a stated choice rather than a measured
/// one: a pointer list is read by an agent that then opens documents, and a
/// list longer than a handful is a context cost with a falling return. An
/// adopter who wants another number passes one.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// How many ranked pointers a route may offer. A route may return more
    /// pointers than this, and every one of them was named by an anchor.
    pub pointers: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Budget { pointers: 5 }
    }
}

/// One purpose the task matched, and what it scored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matched {
    pub purpose: String,
    pub score: u32,
}

/// Why a route offered nothing. [AI integration](../../../../docs/spec/ai-integration.md) keeps the reasons apart because they are
/// different facts about the corpus, and a caller that saw one silence for all
/// of them could not tell a weak cue from an undeclared taxonomy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Silence {
    /// The taxonomy declares no purposes, so there is no intentional structure
    /// to search. Nothing about the task is weak.
    NoPurposes,
    /// The task carries no term this function can match.
    NoTerms,
    /// No declared purpose answers this task.
    NoPurposeMatched,
    /// A purpose matched, and no document under it was reached by a term of the
    /// task. This is the confidence gate.
    NoDocumentReached,
}

impl Silence {
    /// The name a caller branches on.
    ///
    /// It is deliberately not [`Silence::name`]. That is a sentence written for
    /// a person and it is rewritten whenever the wording improves; this is a
    /// token, and a consumer of `headwater route --json` that switched on it
    /// keeps working across such a rewrite. [AI integration](../../../../docs/spec/ai-integration.md) keeps the four reasons apart
    /// because they are different facts about the corpus, and a machine reader
    /// that had to match on prose could not tell them apart at all.
    pub fn token(&self) -> &'static str {
        match self {
            Silence::NoPurposes => "no_purposes",
            Silence::NoTerms => "no_terms",
            Silence::NoPurposeMatched => "no_purpose_matched",
            Silence::NoDocumentReached => "no_document_reached",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Silence::NoPurposes => "the taxonomy declares no purposes, so a task matches nothing",
            Silence::NoTerms => "the task carries no term of two characters or more",
            Silence::NoPurposeMatched => "no declared purpose answers this task",
            Silence::NoDocumentReached => {
                "a purpose matched and no document under it was reached, so the route is silent"
            }
        }
    }
}

/// A route: what was asked, what it matched, and what it offers.
#[derive(Clone, Debug)]
pub struct Route {
    pub task: String,
    /// The terms of the task, in the order they were written.
    pub terms: Vec<String>,
    /// The terms that separate one declared purpose from the others. A term
    /// outside this set matched every purpose or none, and it scored nothing.
    pub separating: Vec<String>,
    /// The terms that separate one document from the others, which is the same
    /// rule at the second surface. A term that most of the corpus carries is
    /// not one of them. A function word is not one where every document is
    /// under an English language regime, because it can offer none of them.
    pub distinctive: Vec<String>,
    /// The anchors the task named outright, in the order it named them.
    pub anchors: Vec<String>,
    /// The purposes that matched, highest first.
    pub matched: Vec<Matched>,
    /// The pointers, in the order a reader should take them.
    pub pointers: Vec<Pointer>,
    /// Why each pointer was offered, one entry for each pointer and in the same
    /// order. [`Route::offers`] reads the two together.
    pub evidence: Vec<Evidence>,
    /// How many ranked pointers the budget removed from this route.
    ///
    /// This is the answer to "were there more". A silent cut destroyed the
    /// difference between "there were three" and "there were fifteen and you
    /// were shown three", and a reader who cannot tell them apart stops
    /// looking. [AI integration](../../../../docs/spec/ai-integration.md) already requires a document removed by an export filter
    /// to be reported, because nothing about the removal is uncertain, and a
    /// removal for cost is the same kind of fact.
    ///
    /// It counts ranked candidates only. A pointer an anchor named is never
    /// removed, so it is never counted here.
    pub withheld: usize,
    /// Why the pointer list is empty, and `None` where it is not.
    pub silence: Option<Silence>,
    /// The paths of the task that the governed scope admits and that no
    /// document governs, in task order (#953). Empty where the task names none.
    pub ungoverned: Vec<Ungoverned>,
    /// How many of the ranked documents carry no summary (#2464). It is read
    /// before the turns and the budget, so the offered pointers, where a
    /// summary helps a document to rank, do not hide the gap.
    pub summaries: Coverage,
}

/// How many documents the lexical step ranked, and how many of them carry no
/// summary. A document that an anchor, an identifier or a name reached is
/// not ranked, so it is in neither count. Both are 0 where nothing ranked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    pub ranked: usize,
    pub without: usize,
    /// The declared name of the facet in the `scent` role, and `None` where
    /// the taxonomy declares none. The text line names it.
    pub facet: Option<String>,
}

impl Coverage {
    /// More than half of the ranked documents carry no summary, which is when
    /// the text report says so. One ranked document of one counts.
    pub fn thin(&self) -> bool {
        self.without * 2 > self.ranked
    }

    /// The line the text report prints, where [`Coverage::thin`] holds. It
    /// states a count and never a score or a confidence (HW-DR-0070), and it
    /// carries no em dash, for the reason the withheld line gives.
    pub fn line(&self) -> Option<String> {
        if !self.thin() {
            return None;
        }
        let documents = match self.ranked {
            1 => "document",
            _ => "documents",
        };
        Some(match &self.facet {
            Some(facet) => {
                let (carry, their) = match self.without {
                    1 => ("carries", "its"),
                    _ => ("carry", "their"),
                };
                format!(
                    "{} of {} ranked {documents} {carry} no {facet}, so the route read only {their} \
                     paths and facet values",
                    self.without, self.ranked
                )
            }
            None => format!(
                "the taxonomy declares no facet in the summary role, so the route read only the \
                 paths and facet values of {} ranked {documents}",
                self.ranked
            ),
        })
    }
}

/// A path of the task that the governed scope admits and that nothing governs.
///
/// The write-time hook asks the route one question per edit, and before #953
/// this case answered with silence: a path the taxonomy expects a `governs`
/// edge to reach, and no edge reaches it. The route states the fact and the
/// front-matter lines that would declare the edge, or why a target written as
/// the path would name another one (#2700), and it writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ungoverned {
    /// The path as the route read it. A `--path` value keeps white space at its
    /// ends, and `\` on a host other than Windows, so this can differ from what
    /// the resolver normalizes the same text to.
    pub path: String,
    /// The relations that govern and whose target admits the anchor kind of a
    /// scope pattern that admits the path, in declaration order. They are read
    /// off the taxonomy and never named here, so an adopter's own governance
    /// relation appears with no change to this crate.
    pub relations: Vec<String>,
}

/// Why a route offered one pointer.
///
/// It states what the route read, and never how likely the pointer is to be
/// right. The scores behind a rank are counts of term overlap and not
/// probabilities, so no member here is a score, and a member named for a
/// confidence would claim a calibration that does not exist
/// ([HW-DR-0070](../../../../docs/decisions/0070-the-matched-purposes-take-turns-at-a-route-budget-and-each-pointer-states-what-reached-it.md)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// The task named a path this document governs. Nothing was ranked.
    Named {
        /// The anchors of the task that this document governs, in task order.
        anchors: Vec<String>,
        /// The edges from this document onto those anchors whose recorded
        /// revision differs from the one their target has now, in task order.
        /// Empty where no such edge is suspect (#953).
        suspect: Vec<Suspect>,
    },
    /// The task wrote an identifier of the document, live or former. Nothing
    /// was ranked (#2025). [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) *Identifiers* states that a former
    /// identifier resolves to the document that lists it.
    Identified {
        /// The identifiers the task wrote, in task order, as [`readings`]
        /// left each word. One that differs from `live` is former.
        identifiers: Vec<String>,
        /// The live identifier of the document, which the pointer also
        /// carries. The text line needs it to say what a former one became.
        live: String,
    },
    /// The task repeated the declared name of the document. Nothing was
    /// ranked ([HW-DR-0109](../../../../docs/decisions/0109-a-task-that-repeats-the-declared-name-of-a-document-names-that-document.md)).
    Titled {
        /// The words of the name, less a leading number, that the task holds
        /// in this order and next to each other.
        words: Vec<String>,
    },
    /// A distinctive term of the task reached the document under a matched
    /// purpose.
    Ranked {
        /// The distinctive terms that reached the document, in task order.
        terms: Vec<String>,
        /// The place of the document in the order by purpose score and then
        /// term score, counted from 1, before the purposes took turns.
        rank: usize,
        /// How many documents passed the gate, which is the length of that
        /// order.
        of: usize,
    },
}

/// A governing edge whose recorded revision differs from the revision its
/// target has now, as [`headwater_graph::Edge::suspect_revisions`] answers it.
///
/// `headwater check` reports the same edge under `relation.target.suspect`.
/// The route names it on the pointer so that a session editing the path meets
/// it at the edit, and not only at the next check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suspect {
    /// The target of the edge as its author wrote it.
    pub target: String,
    /// The revision the edge records as verified.
    pub verified: String,
    /// The revision the resolver states for the target now.
    pub current: String,
}

impl Suspect {
    /// The line under the pointer. It carries no em dash, for the reason the
    /// withheld line gives: in this report the dash marks a pointer.
    pub fn render(&self) -> String {
        format!(
            "suspect: {} was verified at {} and is now at {}, and headwater check reports it",
            self.target, self.verified, self.current
        )
    }
}

impl Evidence {
    /// The evidence as the lines under its pointer in the report: one for what
    /// reached the pointer, and one for each suspect edge.
    pub fn render(&self) -> String {
        match self {
            Evidence::Named { anchors, suspect } => {
                let mut text = format!("governs {}", anchors.join(" "));
                for edge in suspect {
                    text.push('\n');
                    text.push_str(&edge.render());
                }
                text
            }
            Evidence::Identified { identifiers, live } => identifiers
                .iter()
                .map(|written| match written == live {
                    true => format!("names its identifier, {written}"),
                    false => format!("names its former identifier, {written} (now {live})"),
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Evidence::Titled { words } => format!("repeats its name, {}", words.join(" ")),
            Evidence::Ranked { terms, rank, of } => {
                format!("matched {}, rank {rank} of {of}", terms.join(" "))
            }
        }
    }
}

/// One candidate under a matched purpose, before the budget cuts the list.
struct Candidate {
    pointer: Pointer,
    /// The matched purpose it was offered under, which the turns rotate over.
    under: String,
    purpose: u32,
    lexical: u32,
    /// The distinctive terms that reached it.
    terms: Vec<String>,
}

/// What one document scored against the weighted terms of a task.
struct Scored {
    score: u32,
    /// Whether a separating term reached any surface.
    separated: bool,
    /// The separating terms that reached any surface, in task order.
    terms: Vec<String>,
}

/// What the tree holds at one path, as the verb that runs a route sees it.
///
/// This crate reads no file. The verb answers from the tree it loaded, and a
/// caller that holds no tree, such as the read tools of the MCP server,
/// answers [`Entry::Absent`] for every path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    File,
    Directory,
    Absent,
}

/// The readings of one word of a task as a path, longest first, each already
/// normalized as the resolver normalizes an anchor.
///
/// A task names a path the way a person writes one: at the end of a sentence,
/// in parentheses, as a possessive, or with a line number after a colon. So
/// `tools/hw-cargo.`, `tools/hw-cargo's` and `tools/hw-cargo:12` all name
/// `tools/hw-cargo`. The first reading is the word as written, with only the
/// brackets, quotes and punctuation around it taken off. Each later reading
/// takes off one more thing: trailing dots, a possessive, everything from the
/// first colon, and trailing dots again. [`Surface::read_path`] decides which reading the
/// word names, and the word as written is always tried first.
///
/// A word that holds `://` is a URL and has no reading.
fn readings(word: &str) -> Vec<String> {
    let written = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '.');
    if written.contains("://") {
        return Vec::new();
    }
    fn possessive(w: &str) -> &str {
        w.strip_suffix("'s")
            .or_else(|| w.strip_suffix("\u{2019}s"))
            .unwrap_or(w)
    }
    fn line(w: &str) -> &str {
        w.split(':').next().unwrap_or(w)
    }
    fn dots(w: &str) -> &str {
        w.trim_end_matches('.')
    }
    // Dots twice: `tools/hw-cargo's.` ends a sentence with a possessive, and
    // `tools/hw-cargo:12.` ends one with a line number.
    let strips: [fn(&str) -> &str; 4] = [dots, possessive, line, dots];
    let mut shapes: Vec<&str> = vec![written];
    let mut last = written;
    for strip in strips {
        last = strip(last);
        shapes.push(last);
    }
    let mut found: Vec<String> = Vec::new();
    for shape in shapes {
        if shape.is_empty() {
            continue;
        }
        if let Ok(normalized) = headwater_graph::anchors::normalize(shape) {
            if !found.contains(&normalized) {
                found.push(normalized);
            }
        }
    }
    found
}

/// The path that one value of `--path` names, or `None` where it names none.
///
/// Its segments are read as [`headwater_graph::anchors::normalize`] reads the
/// segments of an anchor: a `.` segment and an empty one go, a `..` takes the
/// segment before it, and a path that opens with `/` or that climbs above the
/// repository names nothing. Two things that `normalize` does to an anchor are
/// not done to a value, because each one changes which file the value names
/// (#2649):
///
/// - No white space comes off the ends. An author writes an anchor in a
///   document, where a space at an end is an accident. A caller that gives a
///   path whole gives the name of a file, and `src/tail ` is not `src/tail`.
/// - A `\` becomes `/` on Windows alone, where it separates segments. On every
///   other host it is a character of a name, and `src\main.rs` is one name.
///
/// [`readings`] is for a word of prose, and a caller that gives a path whole
/// gave no prose.
fn whole(path: &str) -> Option<String> {
    let text = match cfg!(windows) {
        true => std::borrow::Cow::Owned(path.replace('\\', "/")),
        false => std::borrow::Cow::Borrowed(path),
    };
    if text.starts_with('/') {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in text.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            other => segments.push(other),
        }
    }
    match segments.is_empty() {
        true => None,
        false => Some(segments.join("/")),
    }
}

/// The four surfaces [AI integration](../../../../docs/spec/ai-integration.md) lets a route read, for one document.
///
/// Held apart rather than joined, because each one weighs differently: a term
/// in the cue an author wrote for this document is worth more than the same
/// term in its path.
struct Surfaces {
    summary: String,
    anchors: String,
    facets: String,
    path: String,
    /// Whether the kind of the document is under an English language regime,
    /// which is what makes [`FUNCTION_WORDS`] the right list to read it with.
    english: bool,
}

impl Surfaces {
    /// Whether any surface holds the term. This is the reading the corpus-wide
    /// frequency count uses, because a term is distinctive or not about the
    /// document as a whole.
    fn holds(&self, term: &str) -> bool {
        holds(&self.summary, term)
            || holds(&self.anchors, term)
            || holds(&self.facets, term)
            || holds(&self.path, term)
    }

    /// Whether the term may be the reason to offer this document, where a
    /// surface holds it.
    fn admits(&self, term: &Weighted) -> bool {
        term.separating && !(self.english && term.function)
    }

    /// The score over weighted terms, and whether a separating term reached
    /// this document at all.
    ///
    /// Two answers rather than one, because the two decide different things.
    /// The score orders a list. The second decides membership, and [AI integration](../../../../docs/spec/ai-integration.md) puts
    /// the cost there: "a wrong pointer costs more than a missing one". A
    /// document that the task reached only through a term most of the corpus
    /// carries was not distinguished from anything, and offering it is a guess
    /// dressed as an answer. So is one that it reached only through `on`. A
    /// function word still scores, so the order is the order of the counts.
    fn score(&self, weighted: &[Weighted]) -> Scored {
        let mut score = 0;
        let mut separated = false;
        let mut terms = Vec::new();
        for term in weighted {
            let mut surface = 0;
            if holds(&self.summary, &term.term) {
                surface += 3;
            }
            if holds(&self.anchors, &term.term) {
                surface += 2;
            }
            if holds(&self.facets, &term.term) {
                surface += 1;
            }
            if holds(&self.path, &term.term) {
                surface += 1;
            }
            score += surface * term.weight;
            if surface > 0 && self.admits(term) {
                separated = true;
                terms.push(term.term.clone());
            }
        }
        Scored {
            score,
            separated,
            terms,
        }
    }
}

impl Surface<'_> {
    /// Route a task description to pointers.
    pub fn route(&self, task: &str, budget: Budget) -> Route {
        self.route_in(task, budget, &|_| Entry::Absent)
    }

    /// Route a task description, reading which paths of it are on the tree
    /// through `tree` (#953). A word is read as the path it names as written
    /// wherever the tree holds that path, and never as a shorter one, so the
    /// verb that holds the tree passes it here. [`Surface::route`] is this with
    /// a tree that holds nothing.
    pub fn route_in(&self, task: &str, budget: Budget, tree: &dyn Fn(&str) -> Entry) -> Route {
        self.route_through(task, budget, tree, &|_| None)
    }

    /// Route a task description as [`Surface::route_in`] does, and read each
    /// path of it through `real` as well (#1433). `real` gives the path of the
    /// file a path reaches through the symlinks along it, where that file is
    /// inside the root, and `None` for a link that dangles, loops or leads out
    /// of the root. The documents that govern the real path are named beside
    /// those that govern the path as written, and a path that nothing governs
    /// is proposed as the real path, because an edge onto a link governs the
    /// spelling and not the file.
    pub fn route_through(
        &self,
        task: &str,
        budget: Budget,
        tree: &dyn Fn(&str) -> Entry,
        real: &dyn Fn(&str) -> Option<String>,
    ) -> Route {
        self.route_paths(task, &[], budget, tree, real)
    }

    /// Route a task description as [`Surface::route_through`] does, and each
    /// path of `paths` whole (#2649).
    ///
    /// A caller that holds a path and no prose, such as a hook, gives it here.
    /// A value has its segments read as an anchor has ([`whole`]) and is read
    /// as one path: it is never split on white space, no white space and no
    /// punctuation is taken off its ends, and the tree
    /// is not asked which reading it names, because it has one. So a file named
    /// `src/a b.rs` is never read as `src/a`, and `notes~` never as `notes`.
    ///
    /// The lexical steps read one text: the task, then each value, with a
    /// space between. So a route for one path as a value ranks what the route
    /// for that path as a task ranked, and [`Route::task`] holds that text.
    pub fn route_paths(
        &self,
        task: &str,
        paths: &[String],
        budget: Budget,
        tree: &dyn Fn(&str) -> Entry,
        real: &dyn Fn(&str) -> Option<String>,
    ) -> Route {
        let words = task;
        let text = std::iter::once(task)
            .chain(paths.iter().map(String::as_str))
            .filter(|part| !part.is_empty())
            .collect::<Vec<&str>>()
            .join(" ");
        let task = text.as_str();
        let terms = terms(task);
        let mut route = Route {
            task: task.to_string(),
            terms: terms.clone(),
            separating: Vec::new(),
            distinctive: Vec::new(),
            anchors: Vec::new(),
            matched: Vec::new(),
            pointers: Vec::new(),
            evidence: Vec::new(),
            withheld: 0,
            silence: None,
            ungoverned: Vec::new(),
            summaries: Coverage {
                facet: self.scent.clone(),
                ..Coverage::default()
            },
        };

        // Step 0. An anchor the task named outright. This is an identity and
        // not a guess: the task holds a path, a resolver already normalized
        // that path into a node of the graph, and the documents that govern it
        // are the answer. It runs before the purposes because no lexical score
        // competes with an identity, and it is the one step that answers a task
        // in which no purpose has any scent at all.
        // The set is the union over every anchor the task named, and it is a
        // set: `governing_docs_for_path` deduplicates inside one anchor and
        // cannot see across them, so a document that governs two of the named
        // paths would otherwise be offered twice.
        // The anchors and the ungoverned paths read the words of the task
        // and the values apart, and never the joined text: a value is one
        // path, whatever white space it holds.
        route.anchors = self.named_anchors(words, paths, tree, real);
        route.ungoverned = self.ungoverned_in_scope(words, paths, tree, real);
        let mut anchored: Vec<Pointer> = Vec::new();
        let mut evidence: Vec<(String, Evidence)> = Vec::new();
        for anchor in &route.anchors {
            for pointer in self.governing_docs_for_path(anchor) {
                let stale = self.suspect_edges(&pointer.path, anchor);
                match evidence.iter_mut().find(|(path, _)| path == &pointer.path) {
                    Some((_, Evidence::Named { anchors, suspect })) => {
                        anchors.push(anchor.clone());
                        for edge in stale {
                            if !suspect.contains(&edge) {
                                suspect.push(edge);
                            }
                        }
                    }
                    _ => evidence.push((
                        pointer.path.clone(),
                        Evidence::Named {
                            anchors: vec![anchor.clone()],
                            suspect: stale,
                        },
                    )),
                }
                if !anchored.contains(&pointer) {
                    anchored.push(pointer);
                }
            }
        }

        // Step 0, second half. A document the task named by its declared name
        // (HW-DR-0109). This is an identity for the reason an anchor is: the
        // author declared the name, and the task repeats it word for word, so
        // nothing was inferred and the purpose gate below has nothing to
        // decide. A document already anchored keeps its anchored evidence and
        // is offered once.
        // The named set is in derived reading precedence, as each other block
        // of the route is: a successor before what it superseded, and a
        // governing document before the one it governs.
        // A document the task named by an identifier, live or former, is
        // named for the same reason (#2025). It runs before the name step,
        // so a document both identified and titled is offered once, as
        // identified.
        let mut named = self.identified_documents(task, &anchored, &mut evidence);
        let skip: Vec<Pointer> = anchored.iter().chain(&named).cloned().collect();
        named.extend(self.named_documents(task, &skip, &mut evidence));
        self.by_precedence(&mut named);

        // The budget never reaches this set, on any of the three branches
        // below. An anchor is an identity and the budget caps the ranking, so
        // removing a document nobody ranked has no declared basis — which is
        // the rule AI integration (docs/spec/ai-integration.md) applies to its other budget, where a bound engine
        // drops satellites before nuclei because nuclearity is declared.
        // `governing_docs_for_path` is a published tool that takes no budget,
        // and this is the step that answers the same question, so the two
        // surfaces have to agree.

        // The budget reaches the named set no more than the anchored one, and
        // for the same reason: it caps the ranking, and nobody ranked these.
        // A route that ranks nothing offers the two blocks as one list,
        // anchored first, built once here so that the two branches which
        // return it cannot disagree on the order.
        let alone = identified(&anchored, &named);
        if self.shape().purposes.is_empty() {
            return route.on_anchors_alone(alone, &evidence, Silence::NoPurposes);
        }
        // A route with no term still offers what it identified (#2649):
        // `x.c` holds no word of two characters, and the documents that
        // govern it are its answer all the same.
        if terms.is_empty() {
            return route.on_anchors_alone(alone, &evidence, Silence::NoTerms);
        }

        // Step 1. The purposes, on the terms that separate them.
        route.separating = terms
            .iter()
            .filter(|term| self.separates(term))
            .cloned()
            .collect();
        for purpose in &self.shape().purposes {
            let mut score = 0;
            for term in &route.separating {
                // `answers` carries the questions the purpose answers, which is
                // the nearest thing a taxonomy holds to a task description, so
                // it outweighs the one-sentence intent beside it.
                if holds(&purpose.answers.join(" "), term) {
                    score += 3;
                } else if holds(purpose.intent.as_deref().unwrap_or_default(), term) {
                    score += 1;
                }
            }
            if score > 0 {
                route.matched.push(Matched {
                    purpose: purpose.name.clone(),
                    score,
                });
            }
        }
        if route.matched.is_empty() {
            return route.on_anchors_alone(alone, &evidence, Silence::NoPurposeMatched);
        }
        route
            .matched
            .sort_by(|a, b| b.score.cmp(&a.score).then(a.purpose.cmp(&b.purpose)));

        // Step 2. The documents under those purposes, ordered lexically within
        // each. The gate is here: a document that no distinctive term of the
        // task reached is not offered.
        let surfaces: Vec<(crate::Document<'_>, Surfaces)> = self
            .documents()
            .into_iter()
            .map(|document| {
                let surfaces = self.surfaces(&document);
                (document, surfaces)
            })
            .collect();
        let weighted = weights(&terms, &surfaces);
        route.distinctive = weighted
            .iter()
            .filter(|term| surfaces.iter().any(|(_, held)| held.admits(term)))
            .map(|term| term.term.clone())
            .collect();

        let mut candidates: Vec<Candidate> = Vec::new();
        for (document, document_surfaces) in &surfaces {
            let Some(purpose) = self.shape().purpose_of(document.kind) else {
                continue;
            };
            let Some(matched) = route
                .matched
                .iter()
                .find(|matched| matched.purpose == purpose.name)
            else {
                continue;
            };
            let scored = document_surfaces.score(&weighted);
            if !scored.separated {
                continue;
            }
            let pointer = self.pointer(document);
            if anchored.contains(&pointer) || named.contains(&pointer) {
                continue;
            }
            candidates.push(Candidate {
                pointer,
                under: matched.purpose.clone(),
                purpose: matched.score,
                lexical: scored.score,
                terms: scored.terms,
            });
        }
        if candidates.is_empty() && anchored.is_empty() && named.is_empty() {
            route.silence = Some(Silence::NoDocumentReached);
            return route;
        }

        // The order is total: two candidates that tie on both scores are
        // separated by their paths, which the census holds one of each.
        candidates.sort_by(|a, b| {
            b.purpose
                .cmp(&a.purpose)
                .then(b.lexical.cmp(&a.lexical))
                .then(a.pointer.path.cmp(&b.pointer.path))
        });
        // The rank is a place in that order, taken before the turns reorder it,
        // because it is the answer to "where did this stand overall".
        let of = candidates.len();
        route.summaries.ranked = of;
        route.summaries.without = candidates
            .iter()
            .filter(|candidate| {
                candidate
                    .pointer
                    .summary
                    .as_deref()
                    .is_none_or(|summary| summary.trim().is_empty())
            })
            .count();
        for (place, candidate) in candidates.iter().enumerate() {
            evidence.push((
                candidate.pointer.path.clone(),
                Evidence::Ranked {
                    terms: candidate.terms.clone(),
                    rank: place + 1,
                    of,
                },
            ));
        }
        let mut candidates = in_turns(candidates, &route.matched);
        // The one place a budget cuts anything. It cuts `Candidate`, which is
        // the private type a ranked guess arrives in, and an anchored pointer
        // is never built into one — so no anchor can be removed here whatever
        // the budget says.
        //
        // The count is taken before the cut, because the cut is what destroys
        // the length that answers "were there more".
        let ranked = budget.pointers.saturating_sub(anchored.len() + named.len());
        route.withheld = candidates.len().saturating_sub(ranked);
        candidates.truncate(ranked);

        // Step 3. Derived reading precedence, over the list the budget left.
        // AI integration (docs/spec/ai-integration.md): "Where two linked documents both match, routing offers a
        // nucleus before its satellite." It runs after the cut rather than
        // before it, because precedence orders a list and does not decide
        // membership: a satellite that outscored its nucleus is still one of
        // the answers, and the nucleus is offered first among those that are.
        //
        // The two blocks are ordered apart. Precedence is an order over
        // documents that both match, and an anchor hit did not match — it was
        // named. To run one pass over the joined list would let a lexical guess
        // displace an identity, which is the trade AI integration (docs/spec/ai-integration.md) makes in the other
        // direction.
        let mut offered: Vec<Pointer> = candidates
            .into_iter()
            .map(|candidate| candidate.pointer)
            .collect();
        self.by_precedence(&mut anchored);
        self.by_precedence(&mut offered);
        route.pointers = anchored;
        route.pointers.extend(named);
        route.pointers.extend(offered);
        route.evidence = evidence_for(&route.pointers, &evidence);
        route
    }

    /// The documents whose identifier, live or former, the task writes as one
    /// word, in task order, less those already anchored. Each one adds its
    /// evidence to `evidence`.
    ///
    /// A word is read through [`readings`], so the prose around it comes off:
    /// `HW-DR-0001.` and `(HW-DR-0001)` both name `HW-DR-0001`. The first
    /// reading the index resolves is the identifier. The match is exact and
    /// keeps case, as [`headwater_graph::index::Index::node`] does, so nothing
    /// is inferred and the purpose gate has nothing to decide.
    fn identified_documents(
        &self,
        task: &str,
        anchored: &[Pointer],
        evidence: &mut Vec<(String, Evidence)>,
    ) -> Vec<Pointer> {
        let mut identified: Vec<Pointer> = Vec::new();
        for word in task.split_whitespace() {
            let Some((written, node)) = readings(word)
                .into_iter()
                .find_map(|reading| Some((reading.clone(), self.graph.index.node(&reading)?)))
            else {
                continue;
            };
            let Some(document) = self.find(&node.path) else {
                continue;
            };
            let pointer = self.pointer(&document);
            if anchored.contains(&pointer) {
                continue;
            }
            match evidence.iter_mut().find(|(path, _)| path == &pointer.path) {
                Some((_, Evidence::Identified { identifiers, .. })) => {
                    if !identifiers.contains(&written) {
                        identifiers.push(written);
                    }
                }
                _ => {
                    evidence.push((
                        pointer.path.clone(),
                        Evidence::Identified {
                            identifiers: vec![written],
                            live: node.id.clone(),
                        },
                    ));
                    identified.push(pointer);
                }
            }
        }
        identified
    }

    /// The documents whose declared name the task repeats, in census order,
    /// less those already anchored. Each one adds its evidence to `evidence`.
    ///
    /// The rule is [`name_words`] and [`repeats`], and HW-DR-0109 states it.
    fn named_documents(
        &self,
        task: &str,
        anchored: &[Pointer],
        evidence: &mut Vec<(String, Evidence)>,
    ) -> Vec<Pointer> {
        let task = words(task);
        let mut named: Vec<Pointer> = Vec::new();
        for document in self.documents() {
            let Some(name) = self.name(&document) else {
                continue;
            };
            let Some(name) = name_words(&name) else {
                continue;
            };
            if !repeats(&task, &name) {
                continue;
            }
            let pointer = self.pointer(&document);
            if anchored.contains(&pointer) || named.contains(&pointer) {
                continue;
            }
            evidence.push((pointer.path.clone(), Evidence::Titled { words: name }));
            named.push(pointer);
        }
        named
    }

    /// The anchors of the graph that the task named outright.
    ///
    /// A word of the task is normalized by the same function the resolver used,
    /// and a hit is an exact match against a node the graph already holds. That
    /// is why no lexical score competes with it: nothing was inferred.
    /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
    /// "the anchor half of `headwater route` match[es] by `Pattern::matches`
    /// over every pattern of every anchor and never by string equality." A
    /// task names a real path, never the pattern (or list of patterns) an
    /// anchor is written as, so what has to hold is whether some anchor's
    /// pattern set *reaches* the word, not whether the word spells an
    /// anchor's own identity.
    /// The suspect edges from the document at `document` onto `anchor`.
    fn suspect_edges(&self, document: &str, anchor: &str) -> Vec<Suspect> {
        self.governing_edges(anchor)
            .filter(|edge| edge.source.path == document)
            .filter_map(|edge| {
                let (verified, current) = edge.suspect_revisions()?;
                Some(Suspect {
                    target: edge.raw_target.clone(),
                    verified: verified.to_string(),
                    current: current.to_string(),
                })
            })
            .collect()
    }

    /// The anchors the task names. A path is read as written and, where it
    /// reaches its file through a symlink inside the root, as that file too
    /// (#1433), and each reading that an edge reaches is an anchor. An edge
    /// reaches a path as [`Surface::anchor_reaches`] states, so the exact path
    /// of a file that is gone is an anchor where an edge names it (#2652).
    ///
    /// The words of the task come first, each read through
    /// [`Surface::read_path`], and then each value of `paths` whole (#2649).
    fn named_anchors(
        &self,
        task: &str,
        paths: &[String],
        tree: &dyn Fn(&str) -> Entry,
        real: &dyn Fn(&str) -> Option<String>,
    ) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        let words = task
            .split_whitespace()
            .filter_map(|word| self.read_path(word, tree));
        for normalized in words.chain(paths.iter().filter_map(|path| whole(path))) {
            let resolved = real(&normalized).filter(|path| *path != normalized);
            for path in std::iter::once(normalized).chain(resolved) {
                if found.contains(&path) {
                    continue;
                }
                if self.anchor_reaches(&path) {
                    found.push(path);
                }
            }
        }
        found
    }

    /// The path one word of a task names, or `None` where it names none.
    ///
    /// Every reading is held against the tree first, longest first, and only
    /// then against the edges. So a file that exists as `tools/a:b.sh` or
    /// `tools/zz.` is read as written, and never as `tools/a` or `tools/zz`,
    /// and `tools/hw-cargo's` names `tools/hw-cargo`. A glob edge admits the
    /// longer string too, and it used to win over the file on the tree
    /// (#953). Where no reading is on the tree, the first that an edge reaches
    /// is the path. An edge that names a path that is gone reaches that path
    /// (#2652), so `src/gone.rs.` at the end of a sentence names `src/gone.rs`.
    /// The MCP tool holds no tree, so it reads the edges alone.
    ///
    /// A word that no reading resolves names the path as written when nothing
    /// was taken off it, which is how a write of a new file is named. Where
    /// something would have to be taken off to name a path, and no shorter
    /// reading exists either, the word names nothing. A wrong path costs more
    /// than a missing one, because the route would propose an edge onto it.
    fn read_path(&self, word: &str, tree: &dyn Fn(&str) -> Entry) -> Option<String> {
        let readings = readings(word);
        if let Some(found) = readings
            .iter()
            .find(|reading| tree(reading) != Entry::Absent)
            .or_else(|| readings.iter().find(|reading| self.anchor_reaches(reading)))
        {
            return Some(found.clone());
        }
        match readings.as_slice() {
            [only] => Some(only.clone()),
            _ => None,
        }
    }

    /// The paths of the task that the governed scope admits and that no
    /// governing edge reaches.
    ///
    /// A word counts only when it holds a `/`, so a prose task whose words
    /// happen to match a pattern such as `site/**` does not. The scope is the
    /// one `taxonomy audit` counts, read through [`Scope::declared`], and the
    /// test is [`Scope`]'s pattern test and no second matcher. What git ignores
    /// is not read here, because this crate runs no version control command:
    /// the verb drops those paths afterward with [`Route::retain_unignored`].
    ///
    /// [`Scope`]: headwater_graph::scope::Scope
    /// [`Scope::declared`]: headwater_graph::scope::Scope::declared
    ///
    /// A path that reaches its file through a symlink inside the root is
    /// tested as that file (#1433): it is not ungoverned where a document
    /// governs either spelling, and the edge it proposes names the file and
    /// never the link.
    ///
    /// A value of `paths` is tested whole and needs no `/`, because the caller
    /// said that it is a path (#2649).
    fn ungoverned_in_scope(
        &self,
        task: &str,
        paths: &[String],
        tree: &dyn Fn(&str) -> Entry,
        real: &dyn Fn(&str) -> Option<String>,
    ) -> Vec<Ungoverned> {
        let scope = headwater_graph::scope::Scope::declared(self.relations());
        let mut found: Vec<Ungoverned> = Vec::new();
        if scope.is_empty() {
            return found;
        }
        let words = task
            .split_whitespace()
            .filter(|word| word.contains('/'))
            .filter_map(|word| self.read_path(word, tree));
        for normalized in words.chain(paths.iter().filter_map(|path| whole(path))) {
            // A directory is not a path an edge governs one file of.
            if tree(&normalized) == Entry::Directory {
                continue;
            }
            if !self.governing_docs_for_path(&normalized).is_empty() {
                continue;
            }
            let normalized = real(&normalized).unwrap_or(normalized);
            if found.iter().any(|seen| seen.path == normalized) {
                continue;
            }
            let kinds: Vec<&str> = scope
                .members
                .iter()
                .filter(|member| {
                    member
                        .pattern
                        .as_ref()
                        .is_ok_and(|pattern| pattern.matches(&normalized))
                })
                .map(|member| member.anchor_kind.as_str())
                .collect();
            if kinds.is_empty() || !self.governing_docs_for_path(&normalized).is_empty() {
                continue;
            }
            let relations = self
                .relations()
                .relations
                .iter()
                .filter(|relation| relation.governs() == Governs::Source)
                .filter(|relation| relation.to.iter().any(|to| kinds.contains(&to.as_str())))
                .map(|relation| relation.name.clone())
                .collect();
            found.push(Ungoverned {
                path: normalized,
                relations,
            });
        }
        found
    }

    /// The four surfaces of one document, read once.
    fn surfaces(&self, document: &crate::Document<'_>) -> Surfaces {
        Surfaces {
            summary: self.summary(document).unwrap_or_default(),
            anchors: self.anchor_text(document),
            facets: facet_text(document),
            path: document.path.to_string(),
            english: self
                .shape()
                .language_of(document.kind)
                .is_some_and(|regime| is_english(&regime.tag)),
        }
    }

    /// Whether a term separates one declared purpose from the others.
    ///
    /// A term that no purpose holds separates nothing either, and it is left in
    /// the set: it scores zero against every purpose by arithmetic, and to
    /// filter it here would make the reported set of separating terms a
    /// different thing from the set the scoring used.
    fn separates(&self, term: &str) -> bool {
        let purposes = &self.shape().purposes;
        if purposes.len() < 2 {
            return true;
        }
        !purposes.iter().all(|purpose| {
            holds(&purpose.answers.join(" "), term)
                || holds(purpose.intent.as_deref().unwrap_or_default(), term)
        })
    }

    /// Every anchor this document's edges reach, as one string.
    ///
    /// This is the surface that makes "add rate limiting to the ingest API"
    /// reach the standard that governs `src/ingest/`, which is the example
    /// [AI integration](../../../../docs/spec/ai-integration.md) opens with. It is a read of the graph rather than of the document.
    fn anchor_text(&self, document: &Document<'_>) -> String {
        let mut text = String::new();
        for edge in &self.graph.edges {
            if edge.source.path != document.path {
                continue;
            }
            // `anchor_display`, not `normalized`: this text feeds term
            // matching, and a list anchor's identity encoding is digits and
            // colons that would read as spurious terms — see
            // `Target::anchor_display`.
            if let Some(display) = edge.target.anchor_display() {
                text.push_str(&display);
                text.push(' ');
            }
        }
        text
    }

    /// Order a matched list by derived reading precedence.
    ///
    /// A governing document is moved in front of the one it governs, and the
    /// pass repeats until nothing moves. Adjacent pairs are not enough: a
    /// nucleus can sort four places below its satellite, and a pass that only
    /// swapped neighbours would leave it there. The fixture tree caught that
    /// too.
    ///
    /// The repeat count is bounded by the list length. Precedence over a corpus
    /// is not guaranteed acyclic, and a cycle in it must reorder a list rather
    /// than hang a query an agent is waiting on.
    ///
    /// Public because a shelf index is the third consumer [the taxonomy model](../../../../docs/spec/taxonomy-model.md) names for this
    /// derivation, after a routing result and the document a conflict is
    /// reported against. `headwater generate` calls it. A generator that sorted
    /// its entries by any other rule would disagree with what `route` and
    /// `explain` already tell a reader about the same two documents.
    pub fn by_precedence(&self, pointers: &mut Vec<Pointer>) {
        order_by_precedence(pointers, &self.graph.edges, |edge| {
            self.governing_pair(edge)
        });
    }

    /// The governing path and then the governed path of one edge, or `None`
    /// where the edge ends outside the corpus or its relation governs neither
    /// end.
    fn governing_pair<'e>(&self, edge: &'e Edge) -> Option<(&'e str, &'e str)> {
        let Target::Document { path, .. } = &edge.target else {
            return None;
        };
        match self.governs_of(edge) {
            Governs::Source => Some((&edge.source.path, path)),
            Governs::Target => Some((path, &edge.source.path)),
            Governs::Neither => None,
        }
    }
}

/// [`Surface::by_precedence`] over any list of edges, so that a test can state
/// its cost and its order without a corpus.
///
/// `pair` answers the governing path and then the governed path of one edge.
///
/// The edges are read once, before the first pass, and `pair` is called once
/// for each edge (#2664). Before that, each test of two pointers walked every
/// edge and resolved its relation by name, so one `headwater generate` over
/// this repository spent about three quarters of its time here. A path of the
/// list gets a number, an edge between two paths of the list becomes a pair of
/// numbers, and the passes read that set. The passes themselves did not
/// change, because their search order decides the bytes of every projection
/// that calls this.
fn order_by_precedence<E, F>(pointers: &mut Vec<Pointer>, edges: &[E], pair: F)
where
    F: for<'e> Fn(&'e E) -> Option<(&'e str, &'e str)>,
{
    let mut numbers: HashMap<&str, usize> = HashMap::new();
    // The number of the path at each place, beside the place it started at.
    let mut places: Vec<(usize, usize)> = Vec::with_capacity(pointers.len());
    for (start, pointer) in pointers.iter().enumerate() {
        let next = numbers.len();
        let number = *numbers.entry(pointer.path.as_str()).or_insert(next);
        places.push((number, start));
    }
    let governs: HashSet<(usize, usize)> = edges
        .iter()
        .filter_map(|edge| {
            let (governing, governed) = pair(edge)?;
            Some((*numbers.get(governing)?, *numbers.get(governed)?))
        })
        .collect();
    for _ in 0..places.len() {
        let mut moved = false;
        'pass: for i in 0..places.len() {
            for j in (i + 1)..places.len() {
                if governs.contains(&(places[j].0, places[i].0)) {
                    let governing = places.remove(j);
                    places.insert(i, governing);
                    moved = true;
                    break 'pass;
                }
            }
        }
        if !moved {
            break;
        }
    }
    let mut taken: Vec<Option<Pointer>> = std::mem::take(pointers).into_iter().map(Some).collect();
    pointers.extend(places.iter().filter_map(|&(_, start)| taken[start].take()));
}

/// The task terms that separate one document of the corpus from the others.
///
/// The same rule the purposes are matched on, at the surface below them.
/// [AI integration](../../../../docs/spec/ai-integration.md): "Grade a cue against the alternatives that it competes with at the moment
/// a reader reads it", and its own measure of a summary is distinctiveness
/// against the siblings — "a summary that shares no discriminating term with
/// its siblings cannot separate them". A term that most of the corpus carries
/// is therefore worth nothing here, whatever it means in English.
///
/// **The count alone does not keep a function word out.** In a corpus of two, a
/// term that one document carries is in half of them, so `on` separates exactly
/// as `api` does, and in a corpus of one every term does. A large corpus does
/// not repair it: a summary is one sentence, so most function words are in
/// under half of the summaries at any size. So [`Surfaces::admits`] reads
/// [`FUNCTION_WORDS`] beside the count, for a document under an English
/// language regime (#2984). The weight below is the count for every term, so
/// the list decides what is offered and never how it is ordered.
///
/// The weight is how many documents the term rules *out*: a corpus of thirty
/// where one document carries the term weighs it twenty-nine, and a term every
/// document carries weighs nothing. That is a gradient rather than a threshold,
/// and the difference matters — a threshold discards the only signal a task
/// has as soon as the corpus grows past it, and nothing in the report says why
/// the answer changed. A corpus of one document has no alternatives to compare
/// against, so every term weighs one and every term separates.
fn weights(terms: &[String], corpus: &[(Document<'_>, Surfaces)]) -> Vec<Weighted> {
    terms
        .iter()
        .map(|term| {
            let function = is_function_word(term);
            if corpus.len() < 2 {
                return Weighted {
                    term: term.clone(),
                    weight: 1,
                    separating: true,
                    function,
                };
            }
            let carried = corpus
                .iter()
                .filter(|(_, surfaces)| surfaces.holds(term))
                .count();
            Weighted {
                term: term.clone(),
                weight: (corpus.len() - carried) as u32,
                separating: carried * 2 <= corpus.len(),
                function,
            }
        })
        .collect()
}

/// The ranked candidates, in the order the budget takes them.
///
/// The matched purposes take turns, in the order of their scores. At its turn a
/// purpose offers its best remaining candidate. Inside a purpose the kinds that
/// serve it take turns the same way, in the order of their best candidate. A
/// purpose or a kind with nothing left is passed over. So one purpose takes
/// every slot only where no other matched purpose has a candidate, and one kind
/// takes every slot of a purpose only where no other kind of it has one.
///
/// The input arrives in the total order, and every choice here is a position in
/// it, so the result is total as well.
fn in_turns(candidates: Vec<Candidate>, matched: &[Matched]) -> Vec<Candidate> {
    use std::collections::VecDeque;
    // One list of kind queues for each purpose, in the order of `matched`.
    let mut purposes: Vec<Vec<(String, VecDeque<Candidate>)>> =
        matched.iter().map(|_| Vec::new()).collect();
    for candidate in candidates {
        let Some(at) = matched
            .iter()
            .position(|known| known.purpose == candidate.under)
        else {
            continue;
        };
        let kinds = &mut purposes[at];
        match kinds
            .iter_mut()
            .find(|(kind, _)| kind == &candidate.pointer.kind)
        {
            Some((_, queue)) => queue.push_back(candidate),
            None => kinds.push((candidate.pointer.kind.clone(), VecDeque::from([candidate]))),
        }
    }
    let mut turns: Vec<VecDeque<Candidate>> = purposes
        .into_iter()
        .map(|kinds| {
            let mut queues: Vec<VecDeque<Candidate>> =
                kinds.into_iter().map(|(_, queue)| queue).collect();
            let mut order = VecDeque::new();
            while taken_in_turn(&mut queues, |candidate| order.push_back(candidate)) {}
            order
        })
        .collect();
    let mut order = Vec::new();
    while taken_in_turn(&mut turns, |candidate| order.push(candidate)) {}
    order
}

/// One turn over a set of queues: the front of each queue that has one, in
/// queue order. It answers whether anything was taken.
fn taken_in_turn(
    queues: &mut [std::collections::VecDeque<Candidate>],
    mut take: impl FnMut(Candidate),
) -> bool {
    let mut taken = false;
    for queue in queues {
        if let Some(candidate) = queue.pop_front() {
            take(candidate);
            taken = true;
        }
    }
    taken
}

/// The evidence for each pointer, in the order of the pointers.
///
/// A route offers a document once, so its path is the key.
fn evidence_for(pointers: &[Pointer], known: &[(String, Evidence)]) -> Vec<Evidence> {
    pointers
        .iter()
        .filter_map(|pointer| {
            known
                .iter()
                .find(|(path, _)| path == &pointer.path)
                .map(|(_, evidence)| evidence.clone())
        })
        .collect()
}

/// One task term, against the corpus it is asked of.
struct Weighted {
    term: String,
    /// How many documents it rules out, which is what orders a list.
    weight: u32,
    /// Whether at most half the corpus carries it. A document is offered only
    /// on a term that separates, and [`Surfaces::admits`] says which of those
    /// may offer it.
    separating: bool,
    /// Whether it is one of [`FUNCTION_WORDS`].
    function: bool,
}

/// The function words of English: a word that joins or points and that says
/// nothing about the subject of a task (#2984).
///
/// The classes are the articles and the other determiners, the personal and
/// relative pronouns, the prepositions, the conjunctions, the auxiliary and
/// modal verbs, the interrogatives, `no` and `not`. The stubs that [`terms`]
/// makes of a contraction are here too: `don't` gives `don`, and `we'll` gives
/// `ll`. No adverb is in the list but `also` and `then`, which join as a
/// conjunction does. Nor is a word with a common technical reading: `us`, `up`,
/// `down`, `off`, `go`, `id`, `like`, `use` and `done`. A word that is wrongly
/// absent costs one guessed pointer, and a word that is wrongly present hides a
/// document, so a doubtful word stays out.
///
/// Lowercase, as [`terms`] writes a term, and sorted, because
/// [`is_function_word`] searches it by halves.
#[rustfmt::skip]
const FUNCTION_WORDS: &[&str] = &[
    "about", "above", "across", "after", "against", "ain", "all", "along", "also", "although",
    "am", "among", "amongst", "an", "and", "another", "any", "are", "aren", "around", "as",
    "at", "be", "because", "been", "before", "behind", "being", "below", "beneath", "beside",
    "besides", "between", "beyond", "both", "but", "by", "can", "cannot", "could", "couldn",
    "despite", "did", "didn", "do", "does", "doesn", "doing", "don", "during", "each", "either",
    "every", "except", "for", "from", "had", "hadn", "has", "hasn", "have", "haven", "having",
    "he", "her", "hers", "herself", "him", "himself", "his", "how", "if", "in", "inside",
    "into", "is", "isn", "it", "its", "itself", "ll", "may", "me", "might", "mightn", "mine",
    "must", "mustn", "my", "myself", "near", "neither", "no", "nor", "not", "of", "on", "onto",
    "or", "other", "ought", "our", "ours", "ourselves", "out", "outside", "over", "per", "re",
    "same", "shall", "shan", "she", "should", "shouldn", "since", "so", "some", "such", "than",
    "that", "the", "their", "theirs", "them", "themselves", "then", "there", "these", "they",
    "this", "those", "though", "through", "throughout", "till", "to", "toward", "towards",
    "under", "underneath", "unless", "until", "upon", "ve", "via", "was", "wasn", "we", "were",
    "weren", "what", "whatever", "when", "whenever", "where", "whereas", "wherever", "whether",
    "which", "whichever", "while", "who", "whoever", "whom", "whose", "why", "will", "with",
    "within", "without", "won", "would", "wouldn", "yet", "you", "your", "yours", "yourself",
    "yourselves",
];

/// Whether a term, as [`terms`] writes it, is a function word of English.
fn is_function_word(term: &str) -> bool {
    FUNCTION_WORDS.binary_search(&term).is_ok()
}

/// Whether the primary subtag of a BCP 47 tag is English: `en`, `en-US` and
/// `EN-gb`, and not `enm`.
fn is_english(tag: &str) -> bool {
    tag.split('-')
        .next()
        .is_some_and(|primary| primary.eq_ignore_ascii_case("en"))
}

/// Whether a text holds a term, as one of its terms.
///
/// A substring match would make `api` reach `rapid`, and a route that offered a
/// document for that reason is the wrong pointer [AI integration](../../../../docs/spec/ai-integration.md) says costs more than a
/// missing one.
fn holds(text: &str, term: &str) -> bool {
    terms(text).iter().any(|word| word == term)
}

/// The words of a text, lowercased, in the order written, with every repeat
/// kept.
///
/// [`terms`] splits the same way and keeps the first of each word, which is
/// right for a score and wrong for a phrase: "the X of the Y" has to stay five
/// words long for [`repeats`] to find it.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() >= 2)
        .map(str::to_lowercase)
        .collect()
}

/// The words a task has to repeat to name a document by its declared name, or
/// nothing where the name can name nothing (HW-DR-0109).
///
/// One leading word made only of digits comes off, because the decision
/// shelves number their titles (`12 — Migration path for an existing corpus`)
/// and a person who types the title leaves the number out. A name of fewer
/// than two words remaining names nothing: one word is a term, and a term that
/// the name holds is a lexical hit that the purpose gate decides, not an
/// identity.
fn name_words(name: &str) -> Option<Vec<String>> {
    let mut words = words(name);
    if words
        .first()
        .is_some_and(|word| word.chars().all(|c| c.is_ascii_digit()))
    {
        words.remove(0);
    }
    (words.len() >= 2).then_some(words)
}

/// Whether the task holds the words of a name in the same order and next to
/// each other.
///
/// A run and not a set. A set of words lets the function words of a name match
/// wherever a task scatters them, and HW-DR-0071 measured that function words
/// reach wrong documents at every threshold. A run of two or more words is a
/// phrase the author wrote, so `fix the format` repeats no name and
/// `schema format` repeats one.
fn repeats(task: &[String], name: &[String]) -> bool {
    !name.is_empty() && task.windows(name.len()).any(|window| window == name)
}

/// The anchored pointers and then the named ones, as one list for a route that
/// offers nothing ranked.
fn identified(anchored: &[Pointer], named: &[Pointer]) -> Vec<Pointer> {
    let mut pointers = anchored.to_vec();
    pointers.extend(named.iter().cloned());
    pointers
}

/// The scalar facet values of a document, as one string.
///
/// Values and not keys. A key is the taxonomy's word and it is the same on
/// every document of the kind, so it separates nothing.
fn facet_text(document: &Document<'_>) -> String {
    let mut text = String::new();
    for entry in document.facets {
        if let Some(scalar) = entry.value.value.as_scalar() {
            text.push_str(&scalar.text);
            text.push(' ');
        }
    }
    text
}

impl Route {
    /// Each pointer with the evidence for it.
    ///
    /// The evidence is `None` only for a route built by hand with fewer entries
    /// than pointers. Every route [`Surface::route`] returns carries one entry
    /// for each pointer.
    pub fn offers(&self) -> impl Iterator<Item = (&Pointer, Option<&Evidence>)> {
        self.pointers
            .iter()
            .enumerate()
            .map(|(at, pointer)| (pointer, self.evidence.get(at)))
    }

    /// Finish a route that has no ranking to do, on the pointers its anchors
    /// named.
    ///
    /// Two branches arrive here: a corpus whose taxonomy declares no purposes,
    /// which is the corpus of an adopter on the first day, and a task that
    /// matched none of the purposes a taxonomy does declare. A bare file path
    /// is such a task, so this is the branch every impact-detection call takes.
    ///
    /// They are one function because they were two copies of the same four
    /// lines, and each copy cut the anchored set to the budget while the third
    /// branch of `route` carried it whole. One copy cannot disagree with
    /// itself. This one takes no budget, so no edit here can reintroduce the
    /// cut without changing the signature.
    fn on_anchors_alone(
        mut self,
        anchored: Vec<Pointer>,
        evidence: &[(String, Evidence)],
        silence: Silence,
    ) -> Route {
        self.evidence = evidence_for(&anchored, evidence);
        self.pointers = anchored;
        if self.pointers.is_empty() {
            self.silence = Some(silence);
        }
        self
    }

    /// Drop each ungoverned path that git ignores (#951's owner ruling:
    /// "nobody governs a cache"). The verb calls this, because this crate reads
    /// no version control, and it reads git only where the list is not empty.
    pub fn retain_unignored(&mut self, ignored: &headwater_graph::scope::Ignored) {
        self.ungoverned.retain(|entry| !ignored.covers(&entry.path));
    }

    /// The route as text: what it matched, and what it offers.
    ///
    /// A silent route prints why it is silent. [AI integration](../../../../docs/spec/ai-integration.md) makes silence a result,
    /// and a caller that could not tell "no purpose answers this" from "the
    /// corpus declares none" would debug the wrong file.
    ///
    /// `mode` is [`ColorMode::Plain`] for every machine reader — the JSON
    /// document and the MCP tool both carry this text — and the terminal state
    /// of standard output for the one human caller. `docs/interfaces/headwater-route.md`
    /// states that the default senses the stream and colors only there, and
    /// `tools/engine/color-fixtures.sh` attaches a real terminal to hold it.
    pub fn render(&self, mode: ColorMode) -> String {
        self.render_at(mode, Some(headwater_check::fill::WIDTH))
    }

    /// The route as text, folded at `width` columns, or never folded where
    /// `width` is `None`.
    ///
    /// The MCP `route` tool passes `None` (#1248). A fold hangs a pointer's
    /// continuation four columns in, which is the indent of an evidence line,
    /// so a reader of that text could not tell the two apart. The tool carries
    /// the parts as `structuredContent`, and its text is for a person to read,
    /// one line to a pointer.
    pub fn render_at(&self, mode: ColorMode, width: Option<usize>) -> String {
        use std::fmt::Write;
        let fold = |text: &str| match width {
            Some(width) => headwater_check::fill::filled(text, width),
            None => text.to_string(),
        };
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{}",
            paint(Role::Heading, &format!("route {:?}", self.task), mode)
        );
        // The terms and the distinctive terms are the task read back, which
        // HW-DR-0045's table calls already-stated text and gives dim weight.
        let _ = writeln!(
            out,
            "{}",
            dim(&format!("  terms {}", self.terms.join(" ")), mode)
        );
        if !self.distinctive.is_empty() {
            let _ = writeln!(
                out,
                "{}",
                dim(
                    &format!("  distinctive {}", self.distinctive.join(" ")),
                    mode
                )
            );
        }
        for anchor in &self.anchors {
            let _ = writeln!(out, "  names the anchor {}", visible(anchor));
        }
        // No em dash on any of these lines, for the reason the withheld line
        // below gives: in this report the dash marks a pointer.
        for entry in &self.ungoverned {
            let _ = writeln!(
                out,
                "  {} is in the governed scope, and nothing governs it",
                visible(&entry.path)
            );
            if entry.relations.is_empty() {
                out.push_str("    no declared relation that governs takes it as a target\n");
                continue;
            }
            // A target is normalized before it is compared with a path, so a
            // target written as this path can name another path. That edge
            // would never govern this one, so the route does not propose it.
            // Both lines keep the four columns by which a hook copies them.
            let read = headwater_graph::anchors::normalize(&entry.path);
            if read.as_deref() != Ok(entry.path.as_str()) {
                let why = match read {
                    Ok(other) => format!(
                        "a target written as this path is read as {}, which is another path",
                        visible(&other)
                    ),
                    Err(_) => "no target written as this path can name it".to_string(),
                };
                let _ = writeln!(out, "    no edge is proposed, because {why}");
                out.push_str("    a pattern that matches this path can govern it\n");
                continue;
            }
            out.push_str("    a document declares the edge in its front matter:\n");
            out.push_str("    relations:\n");
            for relation in &entry.relations {
                let _ = writeln!(
                    out,
                    "      {}:\n        - {}",
                    visible(relation),
                    visible(&entry.path)
                );
            }
        }
        match self.matched.is_empty() {
            true => out.push_str("  no purpose matched\n"),
            false => {
                for matched in &self.matched {
                    let _ = writeln!(out, "  purpose {} {}", matched.purpose, matched.score);
                }
            }
        }
        if let Some(silence) = &self.silence {
            let _ = writeln!(out, "  {}", silence.name());
            return out;
        }
        // Filled first and painted after, in that order and not the other one.
        // `headwater_check::fill::filled` measures a line in characters, and an
        // SGR sequence is characters that occupy no column: a path painted
        // before the fold would push the fold six characters early and leave
        // the reset code counted as a word. So the pointer is composed plain,
        // folded, and the path is painted in place afterwards. A path that
        // holds a space can be split by the fold, and then it is left unpainted
        // rather than painted in half; the unfolded text never splits one.
        //
        // The evidence line under a pointer is the task read back, so it is
        // dim like the terms line. It carries no em dash, for the reason the
        // withheld line below gives.
        for (pointer, evidence) in self.offers() {
            // `Pointer::render` writes the path through `visible`, so the
            // text to paint is the escaped path and not the raw one (#2069).
            let shown = visible(&pointer.path);
            let folded = fold(&format!("  {}\n", pointer.render()));
            out.push_str(&folded.replacen(&*shown, &paint(Role::Path, &shown, mode), 1));
            if let Some(evidence) = evidence {
                for said in evidence.render().lines() {
                    let folded = fold(&format!("    {}\n", visible(said)));
                    for line in folded.lines() {
                        let _ = writeln!(out, "{}", dim(line, mode));
                    }
                }
            }
        }
        // Printed only where the budget removed something, so a route that cut
        // nothing renders exactly as it did before. The line carries no em dash,
        // because in this report the dash separates a document from its
        // summary, and a reader would take the count for a document. No hook
        // reads the dash any more: `.claude/hooks/lib.sh` reads the pointers
        // from `route --json` (HW-OBL-0149, #953).
        if self.withheld > 0 {
            let more = match self.withheld {
                1 => "pointer",
                _ => "pointers",
            };
            let _ = writeln!(
                out,
                "{}",
                dim(
                    &format!("  the budget withheld {} more {more}", self.withheld),
                    mode
                )
            );
        }
        // Printed only where most ranked documents carry no summary, so a route
        // over a summarized corpus renders as it did before (#2464).
        if let Some(line) = self.summaries.line() {
            for folded in fold(&format!("  {}\n", visible(&line))).lines() {
                let _ = writeln!(out, "{}", dim(folded, mode));
            }
        }
        out
    }
}

/// What the route report paints, and the one property that holds over all of it.
///
/// A table of `(what, the escape the palette gives it)`, in the shape
/// `headwater_check::paint::tests` and `engine/crates/cli/tests/width.rs`
/// already set. These are necessary and not sufficient: a call site that hands
/// `ColorMode::Plain` to a renderer forever passes every one of them, which is
/// what `tools/engine/color-fixtures.sh` attaches a real terminal to catch.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pointer;

    /// The search by halves needs the order, and [`terms`] writes no term that
    /// an uppercase or a one-letter entry could equal.
    #[test]
    fn the_function_words_are_sorted_with_no_duplicate_and_each_is_a_term() {
        for pair in FUNCTION_WORDS.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?}");
        }
        for word in FUNCTION_WORDS {
            assert_eq!(terms(word), [*word]);
            assert!(is_function_word(word), "{word}");
        }
    }

    /// A contraction reaches the gate as its stubs, and a word with a common
    /// technical reading still offers a document.
    #[test]
    fn the_function_words_hold_the_stubs_and_leave_the_technical_words_out() {
        for word in terms("don't doesn't isn't we'll they've you're cannot") {
            assert!(is_function_word(&word), "{word}");
        }
        for word in [
            "us", "up", "down", "off", "go", "id", "like", "use", "done", "api", "queue",
        ] {
            assert!(!is_function_word(word), "{word}");
        }
    }

    /// The weight multiplies what the surfaces give. A rare term in the summary
    /// (3 * 7) outranks a common one in the summary and the path (4 * 4), and
    /// the surfaces alone put them the other way.
    #[test]
    fn a_term_scores_the_product_of_its_surfaces_and_its_weight() {
        let weighted = [("heater", 7), ("ledger", 4)].map(|(term, weight)| Weighted {
            term: term.to_string(),
            weight,
            separating: true,
            function: false,
        });
        let score = |summary: &str, path: &str| {
            let surfaces = Surfaces {
                summary: summary.to_string(),
                anchors: String::new(),
                facets: String::new(),
                path: path.to_string(),
                english: true,
            };
            surfaces.score(&weighted).score
        };
        assert_eq!(score("The heater warms the shed.", "docs/zinc.md"), 21);
        assert_eq!(score("The ledger closes each night.", "docs/ledger.md"), 16);
    }

    #[test]
    fn an_english_tag_is_read_by_its_primary_subtag() {
        for tag in ["en", "EN", "en-US", "en-GB", "En-au"] {
            assert!(is_english(tag), "{tag}");
        }
        for tag in ["fr", "enm", "", "fr-en", "x-en"] {
            assert!(!is_english(tag), "{tag}");
        }
    }

    /// The text with every SGR sequence removed.
    ///
    /// Written here rather than taken from the painter, because the property
    /// below is that color adds escape sequences and changes nothing else, and
    /// a stripper that shared code with the painter could not state it.
    fn stripped(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c != '\u{1b}' {
                out.push(c);
                continue;
            }
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        }
        out
    }

    /// A route with one of everything the report can print: a task, terms,
    /// distinctive terms, an anchor, a matched purpose, a pointer and a
    /// withheld count. A route missing any of them would leave a painted line
    /// unreached, and an unreached line is where a mode goes unthreaded.
    fn route() -> Route {
        Route {
            task: "add rate limiting".to_string(),
            terms: vec!["add".to_string(), "rate".to_string()],
            separating: vec!["rate".to_string()],
            distinctive: vec!["rate".to_string()],
            anchors: vec!["HW-DR-0045".to_string()],
            matched: vec![Matched {
                purpose: "behavior".to_string(),
                score: 7,
            }],
            pointers: vec![Pointer {
                path: "docs/decisions/0045-coloring-the-cli-and-where-the-banner-goes.md"
                    .to_string(),
                id: Some("HW-DR-0045".to_string()),
                kind: "decision".to_string(),
                name: None,
                purpose: Some("rationale".to_string()),
                summary: Some("what colors, and where the banner goes".to_string()),
                unwarranted: false,
                outside: None,
                lifecycle: Default::default(),
            }],
            evidence: vec![Evidence::Ranked {
                terms: vec!["rate".to_string()],
                rank: 2,
                of: 5,
            }],
            withheld: 3,
            silence: None,
            ungoverned: Vec::new(),
            summaries: Coverage {
                ranked: 5,
                without: 3,
                facet: Some("summary".to_string()),
            },
        }
    }

    /// A pointer with a path and nothing else that an order reads.
    fn at(path: &str) -> Pointer {
        Pointer {
            path: path.to_string(),
            id: None,
            kind: "decision".to_string(),
            name: None,
            purpose: None,
            summary: None,
            unwarranted: false,
            outside: None,
            lifecycle: Default::default(),
        }
    }

    /// An edge as the order reads one: the declaring path, the target path and
    /// which end the relation makes govern, with the direction already applied.
    type Ends = (String, String, Governs);

    fn edge(source: &str, target: &str, governs: Governs) -> Ends {
        (source.to_string(), target.to_string(), governs)
    }

    /// What `Surface::governing_pair` answers for an edge between two documents.
    fn pair(edge: &Ends) -> Option<(&str, &str)> {
        match edge.2 {
            Governs::Source => Some((&edge.0, &edge.1)),
            Governs::Target => Some((&edge.1, &edge.0)),
            Governs::Neither => None,
        }
    }

    fn paths(pointers: &[Pointer]) -> Vec<&str> {
        pointers
            .iter()
            .map(|pointer| pointer.path.as_str())
            .collect()
    }

    /// The cost of an order does not grow with pairs times edges (#2664).
    ///
    /// 2,000 pointers and 20,000 edges, none of which makes one pointer of the
    /// list govern another, so one pass reads every pair and moves nothing. An
    /// order that walks the edges for each pair makes 2,000,000 pair tests of
    /// 20,000 edges each, which is minutes. An order that reads the edges once
    /// is milliseconds, so the bound of 5 seconds has three orders of margin
    /// and a busy host does not reach it.
    #[test]
    fn an_order_reads_the_edges_once_and_not_once_for_each_pair() {
        let mut pointers: Vec<Pointer> = (0..2_000)
            .map(|n| at(&format!("docs/in/{n:04}.md")))
            .collect();
        let edges: Vec<Ends> = (0..20_000)
            .map(|n| {
                let inside = format!("docs/in/{:04}.md", n % 2_000);
                let other = format!("docs/in/{:04}.md", (n + 1) % 2_000);
                match n % 4 {
                    // A list member governs a document outside the list.
                    0 => edge(&inside, &format!("docs/out/{n}.md"), Governs::Source),
                    // A document outside the list governs a list member.
                    1 => edge(&inside, &format!("docs/out/{n}.md"), Governs::Target),
                    // Two list members, and the relation governs neither.
                    2 => edge(&inside, &other, Governs::Neither),
                    // Two documents outside the list.
                    _ => edge(
                        &format!("docs/out/{n}.md"),
                        &format!("docs/out/{}.md", n + 1),
                        Governs::Source,
                    ),
                }
            })
            .collect();
        let before: Vec<String> = pointers
            .iter()
            .map(|pointer| pointer.path.clone())
            .collect();
        let started = std::time::Instant::now();
        order_by_precedence(&mut pointers, &edges, pair);
        let took = started.elapsed();
        assert_eq!(
            paths(&pointers),
            before,
            "no edge governs inside the list, so nothing moves"
        );
        assert!(
            took < std::time::Duration::from_secs(5),
            "ordering 2,000 pointers against 20,000 edges took {took:?}"
        );
    }

    /// An order that needs several passes still reads each edge once (#2664).
    ///
    /// The cost case above moves nothing, so it makes one pass and cannot tell
    /// a set built before the passes from one built again inside each pass.
    /// This list is a chain written in reverse, which takes a pass for each
    /// move, and the closure counts how often the order asks it for an edge.
    #[test]
    fn an_order_of_several_passes_asks_for_each_edge_once() {
        let mut pointers = vec![at("c"), at("b"), at("a")];
        let edges = vec![
            edge("a", "b", Governs::Source),
            edge("b", "c", Governs::Source),
        ];
        let asked = std::cell::Cell::new(0_usize);
        order_by_precedence(&mut pointers, &edges, |edge| {
            asked.set(asked.get() + 1);
            pair(edge)
        });
        assert_eq!(
            paths(&pointers),
            ["a", "b", "c"],
            "the chain was reordered, so more than one pass ran"
        );
        assert_eq!(asked.get(), edges.len());
    }

    /// The order as it was before #2664, kept as the reference: every test of
    /// two pointers walks every edge. [`order_by_precedence`] must write what
    /// this writes, because the stored projections were written by it.
    fn order_by_walking_the_edges(pointers: &mut Vec<Pointer>, edges: &[Ends]) {
        let governs = |first: &Pointer, second: &Pointer| {
            edges.iter().any(|edge| {
                pair(edge).is_some_and(|(governing, governed)| {
                    governing == first.path && governed == second.path
                })
            })
        };
        for _ in 0..pointers.len() {
            let mut moved = false;
            'pass: for i in 0..pointers.len() {
                for j in (i + 1)..pointers.len() {
                    if governs(&pointers[j], &pointers[i]) {
                        let governing = pointers.remove(j);
                        pointers.insert(i, governing);
                        moved = true;
                        break 'pass;
                    }
                }
            }
            if !moved {
                return;
            }
        }
    }

    /// Both orders of one list, as `summary: path` so that two pointers with
    /// one path stay apart.
    fn both(list: &[&str], edges: &[Ends]) -> (Vec<String>, Vec<String>) {
        let pointers: Vec<Pointer> = list
            .iter()
            .enumerate()
            .map(|(n, path)| Pointer {
                summary: Some(n.to_string()),
                ..at(path)
            })
            .collect();
        let written = |pointers: &[Pointer]| -> Vec<String> {
            pointers
                .iter()
                .map(|pointer| {
                    format!(
                        "{}: {}",
                        pointer.summary.as_deref().unwrap_or(""),
                        pointer.path
                    )
                })
                .collect()
        };
        let (mut new, mut reference) = (pointers.clone(), pointers);
        order_by_precedence(&mut new, edges, pair);
        order_by_walking_the_edges(&mut reference, edges);
        (written(&new), written(&reference))
    }

    /// A name, a list, its edges, and the order where one reading of the rule
    /// states it. A cycle states none, and the reference decides.
    type Case = (
        &'static str,
        Vec<&'static str>,
        Vec<Ends>,
        Option<Vec<&'static str>>,
    );

    /// The order that reads the edges once is the order that walked them, on
    /// each shape that can separate the two (#2664).
    #[test]
    fn an_order_that_reads_the_edges_once_is_the_order_that_walked_them() {
        use Governs::{Neither, Source, Target};
        let cases: Vec<Case> = vec![
            (
                "no edge",
                vec!["c", "a", "b"],
                vec![],
                Some(vec!["0: c", "1: a", "2: b"]),
            ),
            (
                "an empty list",
                vec![],
                vec![edge("a", "b", Source)],
                Some(vec![]),
            ),
            (
                "one pointer",
                vec!["a"],
                vec![edge("a", "a", Source)],
                Some(vec!["0: a"]),
            ),
            (
                "a chain, written in reverse",
                vec!["c", "b", "a"],
                vec![edge("a", "b", Source), edge("b", "c", Source)],
                Some(vec!["2: a", "1: b", "0: c"]),
            ),
            (
                "a nucleus four places below its satellite",
                vec!["satellite", "w", "x", "y", "nucleus"],
                vec![edge("nucleus", "satellite", Source)],
                Some(vec!["4: nucleus", "0: satellite", "1: w", "2: x", "3: y"]),
            ),
            (
                "an edge whose target governs",
                vec!["b", "a"],
                vec![edge("b", "a", Target)],
                Some(vec!["1: a", "0: b"]),
            ),
            (
                "an edge that governs neither end",
                vec!["b", "a"],
                vec![edge("a", "b", Neither)],
                Some(vec!["0: b", "1: a"]),
            ),
            (
                "an edge to a document outside the list",
                vec!["b", "a"],
                vec![edge("a", "out", Source), edge("out", "b", Source)],
                Some(vec!["0: b", "1: a"]),
            ),
            (
                "one edge written twice",
                vec!["b", "a"],
                vec![edge("a", "b", Source), edge("a", "b", Source)],
                Some(vec!["1: a", "0: b"]),
            ),
            (
                "a cycle of two",
                vec!["a", "b"],
                vec![edge("a", "b", Source), edge("b", "a", Source)],
                None,
            ),
            (
                "a cycle of three",
                vec!["a", "b", "c"],
                vec![
                    edge("a", "b", Source),
                    edge("b", "c", Source),
                    edge("c", "a", Source),
                ],
                None,
            ),
            (
                "a cycle of three beside a document that governs into it",
                vec!["x", "a", "b", "c", "top"],
                vec![
                    edge("a", "b", Source),
                    edge("b", "c", Source),
                    edge("c", "a", Source),
                    edge("top", "b", Source),
                ],
                None,
            ),
            (
                "two pointers with one path",
                vec!["b", "a", "b", "a"],
                vec![edge("a", "b", Source)],
                None,
            ),
            (
                "two pointers with one path that an edge joins to itself",
                vec!["a", "b", "a"],
                vec![edge("a", "a", Source)],
                None,
            ),
        ];
        for (name, list, edges, expected) in &cases {
            let (new, reference) = both(list, edges);
            assert_eq!(new, reference, "{name}");
            if let Some(expected) = expected {
                assert_eq!(&new, expected, "{name}");
            }
        }
    }

    /// The same equality over 2,000 lists that no person chose: up to eight
    /// pointers over six paths, up to nine edges, every third one written from
    /// the governed end and every fifth governing neither. The generator is a
    /// fixed sequence, so a failure names a list that fails again.
    #[test]
    fn the_two_orders_agree_on_lists_that_nobody_chose() {
        const PATHS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
        let mut state: u64 = 0x2664;
        let mut next = |below: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from((state >> 33) % below).unwrap_or(0)
        };
        let mut reordered = 0;
        for round in 0..2_000 {
            let list: Vec<&str> = (0..next(9)).map(|_| PATHS[next(6)]).collect();
            let edges: Vec<Ends> = (0..next(10))
                .map(|n| {
                    let governs = if n % 5 == 4 {
                        Governs::Neither
                    } else if n % 3 == 2 {
                        Governs::Target
                    } else {
                        Governs::Source
                    };
                    edge(PATHS[next(6)], PATHS[next(6)], governs)
                })
                .collect();
            let (new, reference) = both(&list, &edges);
            assert_eq!(new, reference, "round {round}: {list:?} under {edges:?}");
            let unordered: Vec<String> = list
                .iter()
                .enumerate()
                .map(|(n, path)| format!("{n}: {path}"))
                .collect();
            if new != unordered {
                reordered += 1;
            }
        }
        // A generator that never made a governing pair would hold nothing.
        assert!(
            reordered > 500,
            "only {reordered} of 2,000 lists were reordered"
        );
    }

    /// The line prints where more than half of the ranked documents carry no
    /// summary, and nowhere else (#2464). Half is not more than half, one of
    /// one is, and a route that ranked nothing prints nothing.
    #[test]
    fn the_summary_line_prints_where_more_than_half_carry_none() {
        let coverage = |ranked, without| Coverage {
            ranked,
            without,
            facet: Some("summary".to_string()),
        };
        let cases = [
            (4, 2, None),
            (
                4,
                3,
                Some("3 of 4 ranked documents carry no summary, so the route read only their paths and facet values"),
            ),
            (
                1,
                1,
                Some("1 of 1 ranked document carries no summary, so the route read only its paths and facet values"),
            ),
            (4, 0, None),
            (0, 0, None),
        ];
        for (ranked, without, line) in cases {
            assert_eq!(
                coverage(ranked, without).line().as_deref(),
                line,
                "{without} of {ranked}"
            );
        }
        let undeclared = Coverage {
            ranked: 2,
            without: 2,
            facet: None,
        };
        assert_eq!(
            undeclared.line().as_deref(),
            Some(
                "the taxonomy declares no facet in the summary role, so the route read only the \
                 paths and facet values of 2 ranked documents"
            )
        );
        let mut route = route();
        route.summaries = coverage(4, 2);
        assert!(!route.render(ColorMode::Plain).contains("carry no summary"));
        route.summaries = coverage(4, 3);
        let plain = route.render(ColorMode::Plain);
        assert!(
            plain.contains("  3 of 4 ranked documents carry no summary"),
            "{plain}"
        );
        assert!(!plain.contains('\u{1b}'), "{}", plain.escape_debug());
        // A silent route returns before the pointers, so it prints no line
        // whatever its count says.
        route.silence = Some(Silence::NoDocumentReached);
        assert!(!route.render(ColorMode::Plain).contains("carry no summary"));
    }

    #[test]
    fn each_line_reaches_the_role_the_palette_gives_it() {
        struct Case {
            what: &'static str,
            opens_with: &'static str,
        }
        let cases = [
            Case {
                what: "the task line is a heading, bold in the default color",
                opens_with: "\u{1b}[1mroute \"add rate limiting\"",
            },
            Case {
                what: "the terms are already-stated text, dim",
                opens_with: "\u{1b}[2m  terms add rate",
            },
            Case {
                what: "the distinctive terms are the same",
                opens_with: "\u{1b}[2m  distinctive rate",
            },
            Case {
                what: "a pointer path is a path, cyan",
                opens_with: "\u{1b}[36mdocs/decisions/0045-",
            },
            Case {
                what: "the evidence under a pointer is the task read back, dim",
                opens_with: "\u{1b}[2m    matched rate, rank 2 of 5",
            },
            Case {
                what: "the withheld count is a count, dim",
                opens_with: "\u{1b}[2m  the budget withheld 3 more pointers",
            },
            Case {
                what: "the count of ranked documents with no summary is a count, dim",
                opens_with: "\u{1b}[2m  3 of 5 ranked documents carry no summary",
            },
        ];
        let painted = route().render(ColorMode::Ansi);
        for case in cases {
            assert!(
                painted.contains(case.opens_with),
                "{}: no `{}` in\n{painted}",
                case.what,
                case.opens_with.escape_debug()
            );
        }
    }

    /// The property no table can state: color adds escape sequences and moves
    /// no other byte. A painter that dropped a word, or that painted before the
    /// fold and so moved a line break, fails here and nowhere else.
    #[test]
    fn color_adds_escape_sequences_and_changes_nothing_else() {
        let route = route();
        assert_eq!(
            stripped(&route.render(ColorMode::Ansi)),
            route.render(ColorMode::Plain)
        );
    }

    /// A hostile pointer path is written escaped and still painted (#2069).
    /// `Pointer::render` writes the path through `visible`, so the paint has
    /// to look for the escaped text. A paint that looked for the raw path
    /// would find nothing and leave the path uncolored.
    #[test]
    fn a_hostile_pointer_path_is_escaped_and_still_painted() {
        let mut route = route();
        route.pointers[0].path = "docs/decisions/0045-x\n::error ::y\u{1b}[31m.md".to_string();
        route.anchors = vec!["a\u{1b}[2Jb".to_string()];
        let painted = route.render(ColorMode::Ansi);
        assert!(
            painted.contains("\u{1b}[36mdocs/decisions/0045-x\\n::error ::y\\x1b[31m.md\u{1b}[0m"),
            "the escaped path is painted cyan:\n{}",
            painted.escape_debug()
        );
        let plain = route.render(ColorMode::Plain);
        assert!(!plain.contains('\u{1b}'), "{}", plain.escape_debug());
        assert!(plain.contains("names the anchor a\\x1b[2Jb"), "{plain}");
    }

    /// The other values a route prints from the tree, a document or the
    /// taxonomy: a declared warrant outside the four values, an ungoverned path
    /// and the name of a relation that could govern it (#2069). Each is
    /// written as visible text, and none opens a line with `::`.
    #[test]
    fn a_hostile_warrant_ungoverned_path_and_relation_are_visible_text() {
        let mut route = route();
        route.pointers[0].outside = Some("\u{1b}[2J::w".to_string());
        route.ungoverned = vec![Ungoverned {
            path: "::error ::src/x\u{1b}[31m.rs".to_string(),
            relations: vec!["::gov\u{1b}[1m".to_string()],
        }];
        let plain = route.render(ColorMode::Plain);
        assert!(!plain.contains('\u{1b}'), "{}", plain.escape_debug());
        let forged: Vec<&str> = plain
            .lines()
            .filter(|line| line.trim_start().starts_with("::"))
            .collect();
        assert!(forged.is_empty(), "{forged:?}");
        for shown in [
            "[warrant `\\x1b[2J::w`",
            "  \\x3a:error ::src/x\\x1b[31m.rs is in the governed scope",
            "      \\x3a:gov\\x1b[1m:\n        - \\x3a:error ::src/x\\x1b[31m.rs\n",
        ] {
            assert!(plain.contains(shown), "no `{shown}` in\n{plain}");
        }
    }

    /// The text of a route whose one ungoverned path is `path`.
    fn ungoverned_text(path: &str) -> String {
        let mut route = route();
        route.ungoverned = vec![Ungoverned {
            path: path.to_string(),
            relations: vec!["governs".to_string()],
        }];
        route.render(ColorMode::Plain)
    }

    /// A target is normalized before it is compared with a path, so a target
    /// written as one of these paths names another path. The route proposes no
    /// edge for it and says what the target is read as (#2700).
    #[test]
    fn no_edge_is_proposed_where_a_target_written_as_the_path_names_another() {
        for (path, read) in [
            ("src/a ", "src/a"),
            (" src/a", "src/a"),
            ("src/a\\b", "src/a/b"),
            ("src/x\u{1b}[31m ", "src/x\\x1b[31m"),
        ] {
            let shown = visible(path);
            let block = format!(
                "  {shown} is in the governed scope, and nothing governs it\n    \
                 no edge is proposed, because a target written as this path is read as {read}, which is another path\n    \
                 a pattern that matches this path can govern it\n"
            );
            let text = ungoverned_text(path);
            assert!(text.contains(&block), "no `{block}` in\n{text}");
            assert!(!text.contains("relations:"), "{text}");
            assert!(!text.contains("governs:"), "{text}");
        }
        // White space alone is no target at all.
        let text = ungoverned_text(" ");
        assert!(
            text.contains(
                "    no edge is proposed, because no target written as this path can name it\n    \
                 a pattern that matches this path can govern it\n"
            ),
            "{text}"
        );
        assert!(!text.contains("relations:"), "{text}");
    }

    /// Where no relation that governs takes the path as a target, no pattern
    /// can govern it either, so the route gives that reason and no advice.
    #[test]
    fn a_path_that_no_relation_takes_gets_no_advice_about_a_pattern() {
        for path in ["src/a", "src/a "] {
            let mut route = route();
            route.ungoverned = vec![Ungoverned {
                path: path.to_string(),
                relations: Vec::new(),
            }];
            let text = route.render(ColorMode::Plain);
            assert!(
                text.contains("    no declared relation that governs takes it as a target\n"),
                "{text}"
            );
            assert!(!text.contains("a pattern that matches"), "{text}");
            assert!(!text.contains("no edge is proposed"), "{text}");
        }
    }

    /// A path that a target can name keeps the proposal, and a space inside
    /// the path changes nothing (#2700).
    #[test]
    fn the_edge_is_proposed_where_a_target_written_as_the_path_names_it() {
        for path in ["src/a", "src/a c.rs"] {
            let text = ungoverned_text(path);
            let block = format!(
                "    a document declares the edge in its front matter:\n    relations:\n      \
                 governs:\n        - {path}\n"
            );
            assert!(text.contains(&block), "no `{block}` in\n{text}");
            assert!(!text.contains("no edge is proposed"), "{text}");
        }
    }

    /// `Plain` writes not one escape byte, which is what every recorded fixture
    /// and both machine readers of this text depend on.
    #[test]
    fn plain_writes_no_escape_byte() {
        assert!(!route().render(ColorMode::Plain).contains('\u{1b}'));
    }

    /// A pointer long enough to fold, painted. The fold runs first and the
    /// paint second, so the line break falls where an unpainted run puts it.
    #[test]
    fn a_folded_pointer_breaks_where_an_unpainted_one_does() {
        let mut route = route();
        route.pointers[0].summary = Some(
            "a summary long enough that the fill has to break it, twice over, so that a paint \
             that ran before the fold would be visible as a line break in a different place"
                .to_string(),
        );
        assert_eq!(
            stripped(&route.render(ColorMode::Ansi)),
            route.render(ColorMode::Plain)
        );
    }

    fn candidate(path: &str, kind: &str, under: &str, purpose: u32) -> Candidate {
        let mut pointer = route().pointers[0].clone();
        pointer.path = path.to_string();
        pointer.kind = kind.to_string();
        Candidate {
            pointer,
            under: under.to_string(),
            purpose,
            lexical: 0,
            terms: Vec::new(),
        }
    }

    /// The turns HW-DR-0070 rules, over a list already in the total order.
    ///
    /// The purpose that scored highest holds the first four candidates, and
    /// before the ruling it took every slot of a budget of four. Now each
    /// purpose offers one in turn, and inside `obligation` the second kind is
    /// offered before the first kind offers again.
    #[test]
    fn the_purposes_take_turns_and_the_kinds_inside_a_purpose_do_too() {
        let matched = [
            Matched {
                purpose: "obligation".to_string(),
                score: 7,
            },
            Matched {
                purpose: "behavior".to_string(),
                score: 3,
            },
        ];
        let ordered = vec![
            candidate("o1", "obligation_record", "obligation", 7),
            candidate("o2", "obligation_record", "obligation", 7),
            candidate("o3", "obligation_record", "obligation", 7),
            candidate("r1", "obligation_register", "obligation", 7),
            candidate("s1", "design_spec", "behavior", 3),
            candidate("i1", "interface_contract", "behavior", 3),
        ];
        let paths: Vec<String> = in_turns(ordered, &matched)
            .into_iter()
            .map(|candidate| candidate.pointer.path)
            .collect();
        assert_eq!(paths, ["o1", "s1", "r1", "i1", "o2", "o3"]);
    }

    /// One matched purpose with one kind keeps the order it arrived in, which
    /// is the order every route with a single purpose had before the ruling.
    #[test]
    fn a_single_purpose_of_a_single_kind_keeps_its_order() {
        let matched = [Matched {
            purpose: "rationale".to_string(),
            score: 4,
        }];
        let ordered = vec![
            candidate("a", "decision", "rationale", 4),
            candidate("b", "decision", "rationale", 4),
            candidate("c", "decision", "rationale", 4),
        ];
        let paths: Vec<String> = in_turns(ordered, &matched)
            .into_iter()
            .map(|candidate| candidate.pointer.path)
            .collect();
        assert_eq!(paths, ["a", "b", "c"]);
    }

    /// A silent route returns early, above the pointer loop, and its own lines
    /// are painted too.
    #[test]
    fn a_silent_route_is_painted_as_well() {
        let mut route = route();
        route.pointers.clear();
        route.silence = Some(Silence::NoPurposeMatched);
        let painted = route.render(ColorMode::Ansi);
        assert!(
            painted.contains("\u{1b}[1mroute \"add rate limiting\""),
            "{painted}"
        );
        assert_eq!(
            stripped(&painted),
            route.render(ColorMode::Plain),
            "a silent route paints nothing but escapes either"
        );
    }

    fn owned(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_string()).collect()
    }

    /// The name rule, on the edges HW-DR-0109 states: the number comes off, a
    /// name of fewer than two words names nothing, and case and punctuation do
    /// not count.
    #[test]
    fn a_name_loses_its_leading_number_and_must_keep_two_words() {
        assert_eq!(
            name_words("12 — Migration path for an existing corpus"),
            Some(owned(&[
                "migration",
                "path",
                "for",
                "an",
                "existing",
                "corpus"
            ]))
        );
        assert_eq!(
            name_words("Relation storage"),
            Some(owned(&["relation", "storage"]))
        );
        // An empty name, a name that is only its number, a name of one word
        // once the number is off, and a name whose only other word is one
        // character long: each names nothing.
        assert_eq!(name_words(""), None);
        assert_eq!(name_words("   "), None);
        assert_eq!(name_words("12 —"), None);
        assert_eq!(name_words("12"), None);
        assert_eq!(name_words("12 — Scope"), None);
        assert_eq!(name_words("12 — A"), None);
        // Only one leading number comes off, and only at the front.
        assert_eq!(name_words("2026 2027 plan"), Some(owned(&["2027", "plan"])));
        assert_eq!(name_words("Phase 2 plan"), Some(owned(&["phase", "plan"])));
        // A word that holds a digit and a letter is a word of the name. Only a
        // word made only of digits is the number.
        assert_eq!(
            name_words("2xx retry policy"),
            Some(owned(&["2xx", "retry", "policy"]))
        );
    }

    /// A task names a document when it holds the words of the name as a run,
    /// and a set of the same words scattered through it is not a run.
    #[test]
    fn a_task_repeats_a_name_only_as_a_run_of_its_words() {
        let name = name_words("2 — Schema format").expect("two words");
        assert!(repeats(&words("Schema format"), &name));
        assert!(repeats(
            &words("why did we pick this SCHEMA-FORMAT?"),
            &name
        ));
        assert!(!repeats(&words("fix the format of the schema"), &name));
        assert!(!repeats(&words("format schema"), &name));
        assert!(!repeats(&words("schema"), &name));

        // A near-verbatim title of another record does not name this one: the
        // run breaks where the two titles differ.
        let other = name_words("Throttling at the edge").expect("three words");
        assert!(!repeats(&words("throttling at the gateway edge"), &other));
        assert!(repeats(
            &words("throttling at the edge, per service"),
            &other
        ));

        // A repeated function word stays in the run, so a task of the same
        // words in a different shape does not match.
        let nested = name_words("The X of the Y").expect("three words of two characters");
        assert_eq!(nested, owned(&["the", "of", "the"]));
        assert!(!repeats(&words("the of"), &nested));
        assert!(!repeats(&[], &nested));
        assert!(!repeats(&words("anything"), &[]));
    }
}
