// SPDX-License-Identifier: Apache-2.0
//! The governs briefing: pairs of a document and the code it governs (#2021).
//!
//! `headwater check` holds that a document points at the right code. It cannot
//! hold that the text says what the code does, because that is a reading. This
//! module states which pairs to read, in which order, and how hard. The reading
//! is an agent's, in its own session, as every other part of a sweep is.
//!
//! # A pair is a declared edge, so no source file becomes a member
//!
//! [HW-DR-0024](../../../../docs/decisions/0024-q24-readability-and-what-a-sweep-can-be-asked-about.md)
//! rules that a slice member is a classified document and a source file is not.
//! This module keeps that. A pair is one edge of a relation in the `governance`
//! family, from a classified document under the slice to an anchor. A code file
//! reaches the briefing only as the target of an edge the graph already
//! declares from a member, so the test a pair passes is stricter than
//! membership, not weaker.
//!
//! # Suspect first, then a sample that a seed fixes
//!
//! A pair is suspect when [`Edge::suspect_revisions`] says so, which is the one
//! comparison `relation.target.suspect` and `headwater route` read. Every
//! suspect pair is listed. The rest follow in the order of a digest of the
//! seed and the pair, up to the sample size in total. A rule that picked a
//! sample with no seed would be an unreproducible sample dressed as a
//! reproducible one, which is why [`crate::plan`] has none. A seeded order is a
//! pure function of the seed and the tree, so two runs with one seed write the
//! same bytes, and the briefing prints the seed so that a reader can repeat it.

use crate::plan::{scalar, within};
use headwater_census::census::{Census, Outcome};
use headwater_check::paint::{paint, ColorMode, Role};
use headwater_graph::declarations::Declarations;
use headwater_graph::edges::{Edge, Target};
use headwater_graph::{Config, Graph};
use std::collections::BTreeMap;

/// The number of pairs a briefing lists when the caller names none.
pub const DEFAULT_SAMPLE: usize = 20;

/// The relation family whose edges to an anchor are pairs.
const GOVERNANCE: &str = "governance";

/// The one depth of reading, and the instruction it names.
pub const DEPTH: &str = "every_claim";
const DEPTH_INSTRUCTION: &str = "Read every sentence of the document that states what the \
                                 governed file does, and give one verdict for each pair.";

/// What one load of the repository supplies to a briefing.
pub struct Inputs<'a> {
    pub census: &'a Census,
    pub graph: &'a Graph,
    pub config: &'a Config,
    pub relations: &'a Declarations,
    /// The digest of the lock, which is also the default seed.
    pub lock: &'a str,
}

/// One document and one anchor it governs, with the revision of each end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub document: String,
    pub id: Option<String>,
    /// The target as a reader types it: the normalized target of the edge,
    /// or, for an anchor over more than one pattern, the patterns joined by
    /// `, `. The normalized identity of such an anchor is an encoding that
    /// holds a comma inside a member, and nobody can read it.
    pub target: String,
    /// The body digest of the document, which `relation.source.body_changed`
    /// compares.
    pub document_revision: String,
    /// The revision the resolver states for the anchor now, where it states one.
    pub target_revision: Option<String>,
    /// The `verified_revision` the edge records, where it records one.
    pub verified: Option<String>,
    pub suspect: bool,
}

/// The pairs of one slice, in the order an agent is to read them.
#[derive(Clone, Debug)]
pub struct Pairs {
    pub lock: String,
    pub under: String,
    pub seed: String,
    pub sample: usize,
    /// The suspect pairs first, then the sampled pairs in the seeded order.
    pub listed: Vec<Pair>,
    /// Every suspect pair in the slice.
    pub suspect: usize,
    /// Every pair in the slice that is not suspect.
    pub eligible: usize,
}

impl Pairs {
    /// Take the pairs under one path.
    pub fn over(inputs: &Inputs, under: &str, sample: usize, seed: Option<&str>) -> Pairs {
        let under = under.trim_end_matches('/').to_string();
        let seed = seed.unwrap_or(inputs.lock).to_string();

        let mut documents = BTreeMap::new();
        for row in &inputs.census.rows {
            if !matches!(row.outcome, Outcome::Typed { .. }) || !within(&row.path, &under) {
                continue;
            }
            let Some(document) = row.document.as_ref() else {
                continue;
            };
            documents.insert(
                row.path.as_str(),
                (
                    scalar(&document.facets, &inputs.config.identifier_facet),
                    document.body_digest().to_string(),
                ),
            );
        }

        // One pair per document and anchor identity. The graph already keeps
        // the first edge of a repeated triple and reports the rest, so this
        // map orders the pairs and takes nothing away.
        let mut pairs: BTreeMap<(String, String), Pair> = BTreeMap::new();
        for edge in &inputs.graph.edges {
            if !governance(edge, inputs.relations) {
                continue;
            }
            let Target::Anchor { revision, .. } = &edge.target else {
                continue;
            };
            let Some((id, body)) = documents.get(edge.source.path.as_str()) else {
                continue;
            };
            let identity = edge.normalized_target();
            let Some(target) = display(edge) else {
                continue;
            };
            let suspect = edge.suspect_revisions().is_some();
            pairs
                .entry((edge.source.path.clone(), identity))
                .or_insert_with(|| Pair {
                    document: edge.source.path.clone(),
                    id: id.clone(),
                    target,
                    document_revision: body.clone(),
                    target_revision: revision.get().map(str::to_string),
                    verified: edge.verified_revision().map(str::to_string),
                    suspect,
                });
        }

        let (suspect, mut rest): (Vec<_>, Vec<_>) =
            pairs.into_iter().partition(|(_, pair)| pair.suspect);
        rest.sort_by_cached_key(|((document, identity), _)| {
            let key = format!("{seed}\n{document}\n{identity}");
            (
                headwater_hash::digest(key.as_bytes()),
                document.clone(),
                identity.clone(),
            )
        });
        let suspect: Vec<Pair> = suspect.into_iter().map(|(_, pair)| pair).collect();
        let rest = rest.into_iter().map(|(_, pair)| pair);
        let (count, eligible) = (suspect.len(), rest.len());
        let room = sample.saturating_sub(count);
        let mut listed = suspect;
        listed.extend(rest.into_iter().take(room));

        Pairs {
            lock: inputs.lock.to_string(),
            under,
            seed,
            sample,
            listed,
            suspect: count,
            eligible,
        }
    }

    /// The pairs listed that are not suspect.
    fn sampled(&self) -> usize {
        self.listed.len() - self.suspect
    }

    /// The briefing, in the engine's own words, in the shape of
    /// [`crate::Plan::render`]: prose, with an uncolored YAML block to copy.
    pub fn render(&self, mode: ColorMode) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let slice = match self.under.is_empty() {
            true => ".",
            false => &self.under,
        };
        let _ = writeln!(
            out,
            "A reading of documents against the code they govern, over {}: {} pairs listed of the \
             {} governs edges to an anchor in the slice.",
            match self.under.is_empty() {
                true => "the whole corpus",
                false => &self.under,
            },
            self.listed.len(),
            self.suspect + self.eligible
        );
        let _ = writeln!(out, "taxonomy: {}", self.lock);
        let _ = writeln!(out, "seed: {}", scalar_yaml(&self.seed));
        let _ = writeln!(out, "depth: {DEPTH}");
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "Read each document below against the file it governs, and say whether the text \
             agrees with the code. Your output is a proposal a person reads and accepts, and it is \
             never a verdict: nothing in this repository gates on it."
        );
        let _ = writeln!(out);

        let _ = writeln!(out, "{}", paint(Role::Heading, "## The pairs", mode));
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{} of the {} suspect pairs, whose recorded revision is not the revision of the \
             target now. All of them are listed, first.",
            self.suspect, self.suspect
        );
        let _ = writeln!(
            out,
            "{} of the {} other pairs, in the order of the seed above, up to {} pairs in total.",
            self.sampled(),
            self.eligible,
            self.sample
        );
        if self.suspect > self.sample {
            let _ = writeln!(
                out,
                "The suspect pairs alone are more than {}, and no suspect pair is dropped.",
                self.sample
            );
        }
        let _ = writeln!(out);
        for pair in &self.listed {
            let _ = writeln!(
                out,
                "- {} governs {}",
                paint(Role::Path, &pair.document, mode),
                paint(Role::Path, &pair.target, mode)
            );
            if let Some(id) = &pair.id {
                let _ = writeln!(out, "    id: {id}");
            }
            let _ = writeln!(out, "    document_revision: {}", pair.document_revision);
            let _ = writeln!(
                out,
                "    target_revision: {}",
                pair.target_revision.as_deref().unwrap_or("none")
            );
            if let Some(verified) = &pair.verified {
                let _ = writeln!(out, "    verified_revision: {verified}");
            }
            let _ = writeln!(
                out,
                "    selected: {}",
                match pair.suspect {
                    true => "suspect",
                    false => "sampled",
                }
            );
        }
        if self.listed.is_empty() {
            let _ = writeln!(out, "Nothing. No document of this slice governs an anchor.");
        }
        let _ = writeln!(out);

        let _ = writeln!(out, "{}", paint(Role::Heading, "## How hard to read", mode));
        let _ = writeln!(out);
        let _ = writeln!(out, "depth: {DEPTH}. {DEPTH_INSTRUCTION}");
        let _ = writeln!(out);

        let _ = writeln!(
            out,
            "{}",
            paint(Role::Heading, "## What to write back", mode)
        );
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "One YAML file. Copy each revision as it is listed, and copy the sentence from the \
             document: never paraphrase it."
        );
        let _ = writeln!(out);
        let _ = writeln!(out, "```yaml");
        let _ = writeln!(out, "taxonomy: {}", self.lock);
        let _ = writeln!(out, "slice: {}", scalar_yaml(slice));
        let _ = writeln!(out, "seed: {}", scalar_yaml(&self.seed));
        let _ = writeln!(out, "depth: {DEPTH}");
        let _ = writeln!(out, "readings:");
        let _ = writeln!(out, "  - document: <a document path from the pairs above>");
        let _ = writeln!(out, "    target: <the target it governs, as listed>");
        let _ = writeln!(out, "    document_revision: <as listed>");
        let _ = writeln!(out, "    target_revision: <as listed>");
        let _ = writeln!(out, "    verdict: <agrees | disagrees | cannot_tell>");
        let _ = writeln!(
            out,
            "    sentence: <the sentence, copied from the document>"
        );
        let _ = writeln!(
            out,
            "    code: <an excerpt, copied from the target>   # optional"
        );
        let _ = writeln!(
            out,
            "    owner: <who answers for a disagreement>   # required for disagrees"
        );
        let _ = writeln!(out, "```");
        let _ = writeln!(out);

        let _ = writeln!(out, "{}", paint(Role::Heading, "## The verdicts", mode));
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "- `agrees`: every sentence that states what the file does is true of the file"
        );
        let _ = writeln!(
            out,
            "- `disagrees`: the sentence you copy states something the file does not do"
        );
        let _ = writeln!(
            out,
            "- `cannot_tell`: the file does not show whether the sentence you copy is true"
        );
        out
    }
}

/// What a command line asked of `--governs`: `None` without the flag, and the
/// sample size and the seed with it, either of which may be absent.
pub type Asked = Option<(Option<usize>, Option<String>)>;

/// The briefing `headwater sweep plan` prints: the plan of [`crate::Plan`]
/// when `governs` is `None`, and the pairs of [`Pairs`] when it holds the
/// sample size and the seed the caller named, either of which may be absent.
pub fn briefing(inputs: &Inputs, under: Option<&str>, governs: Asked, mode: ColorMode) -> String {
    let under = under.unwrap_or("");
    match governs {
        None => crate::Plan::over(
            inputs.census,
            inputs.graph,
            inputs.config,
            inputs.lock,
            under,
        )
        .render(mode),
        Some((sample, seed)) => Pairs::over(
            inputs,
            under,
            sample.unwrap_or(DEFAULT_SAMPLE),
            seed.as_deref(),
        )
        .render(mode),
    }
}

/// The target of an edge to an anchor as a reader types it, and `None` for an
/// edge that ends anywhere else.
///
/// That is the normalized target, or, for an anchor over more than one
/// pattern, the patterns joined by `, `. The briefing prints this string and
/// a reading copies it back, so [`crate::intake`] finds the edge of a reading
/// through this same function.
pub(crate) fn display(edge: &Edge) -> Option<String> {
    let Target::Anchor { patterns, .. } = &edge.target else {
        return None;
    };
    Some(match patterns.len() {
        0 | 1 => edge.normalized_target(),
        _ => patterns
            .iter()
            .map(|member| member.pattern.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    })
}

/// A text as a YAML scalar that reads back as the same text.
///
/// The plain form where it is safe, and a double-quoted scalar everywhere
/// else. A seed is any text a caller types, and the skeleton that carries it
/// is a file an agent copies and `report` parses. A seed with a line break, a
/// `: ` or a leading `#`, written plain, would make that file another mapping
/// or no YAML at all, and `report` would then refuse the whole file.
pub(crate) fn scalar_yaml(text: &str) -> String {
    let plain = text
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric() || "._/".contains(first))
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " ._:/+-".contains(c))
        && !text.contains(": ")
        && !text.ends_with(':')
        && !text.ends_with(' ');
    if plain {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether an edge is of a relation in the governance family.
///
/// The direction is not read. An anchor never declares an edge, so an edge
/// that ends at one is always written from its declaring end, and the caller
/// keeps only edges that end at an anchor.
pub(crate) fn governance(edge: &Edge, relations: &Declarations) -> bool {
    relations
        .named(&edge.declared)
        .is_some_and(|named| named.relation.family.as_deref() == Some(GOVERNANCE))
}
