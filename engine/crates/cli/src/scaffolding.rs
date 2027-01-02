// SPDX-License-Identifier: Apache-2.0
//! What `headwater new` resolves before it scaffolds, and what it prints after.
//!
//! The verb in `main.rs` is the shell: it parses, calls the scaffolder and
//! prints. Who drafted the document and the report of the run are held here,
//! so that a test reads either without a process, and so that the shell does
//! not grow (#1959).

use std::path::Path;

/// What a verb that mints owns for the length of its run, so that the
/// borrowed [`headwater_scaffold::Sources`] can point into it: the index of the
/// corpus, and the claim stores of the refs of the repository it sits in.
pub struct Held {
    pub index: headwater_graph::index::Index,
    pub refs: headwater_scaffold::OnRefs,
}

impl Held {
    /// The index, and the claim stores of every local branch and every
    /// remote-tracking ref, read with no network (#2433). Outside a git work
    /// tree, or where git cannot read the refs, the read holds the reason,
    /// and the bound covers the tree alone.
    pub fn read(loaded: &headwater_api::Session, root: &Path) -> Held {
        let refs = match headwater_vcs::claims_on_refs(root, headwater_check::claim::STORE) {
            Ok(read) => headwater_scaffold::OnRefs {
                read: Ok(read.refs),
                claims: read
                    .claims
                    .into_iter()
                    .map(|(scheme, id, reference)| headwater_scaffold::RefClaim {
                        scheme,
                        id,
                        reference,
                    })
                    .collect(),
            },
            Err(why) => headwater_scaffold::OnRefs {
                read: Err(why),
                claims: Vec::new(),
            },
        };
        Held {
            index: headwater_graph::index::Index::build(&loaded.census, &loaded.config),
            refs,
        }
    }
}

/// What a loaded corpus hands the scaffolder, for `headwater new` and
/// `headwater split` alike, so that the two verbs read one set of sources.
pub fn sources<'a>(
    loaded: &'a headwater_api::Session,
    held: &'a Held,
    root: &'a Path,
) -> headwater_scaffold::Sources<'a> {
    let index = &held.index;
    headwater_scaffold::Sources {
        resolved: &loaded.bound.taxonomy,
        shape: &loaded.shape,
        shelves: &loaded.taxonomy,
        relations: &loaded.relations,
        census: &loaded.census,
        index,
        config: &loaded.config,
        claims: &loaded.claims,
        refs: Some(&held.refs),
        resolvers: &loaded.resolvers,
        root,
        roots: &loaded.consumer.corpus_roots,
        overlay: loaded.consumer.overlay.as_ref(),
    }
}

/// Who drafted a document `headwater new` writes, and where the name came
/// from, so that the report names the origin as it does for every field.
///
/// The terminal resolves it: `--drafted-by` when given, else the root's git
/// `user.name` inside a work tree, else nobody. The protocol surface passes
/// none, because its caller is always a client agent and the git identity
/// would name the person whose checkout it runs in
/// ([HW-DR-0118](../../../../docs/decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md)).
pub struct Drafter {
    pub name: String,
    pub origin: &'static str,
}

impl Drafter {
    pub fn resolve(root: &Path, stated: Option<&str>) -> Result<Option<Drafter>, String> {
        match stated {
            Some(stated) => {
                let name = stated.trim();
                if name.is_empty() || name.chars().any(char::is_control) {
                    return Err(format!(
                        "`--drafted-by` takes a name on one line, and {stated:?} is empty or \
                         holds a control character. Nothing was written"
                    ));
                }
                Ok(Some(Drafter {
                    name: name.to_string(),
                    origin: "--drafted-by",
                }))
            }
            None => Ok(headwater_vcs::user_name(root)
                .filter(|name| !name.chars().any(char::is_control))
                .map(|name| Drafter {
                    name,
                    origin: "git config user.name",
                })),
        }
    }
}

/// What `headwater new` writes to standard output.
///
/// Held apart from the verb so that a test reads the report of a plan without
/// a process and without a tree.
pub fn report(
    plan: &headwater_scaffold::Plan,
    composed: &[headwater_scaffold::write::Composed],
    claimed: Option<&str>,
    drafted_by: Option<&str>,
    recorded: bool,
    mode: crate::paint::ColorMode,
) -> String {
    use crate::paint::{paint, Role};
    use std::fmt::Write;
    let mut out = String::new();

    for file in composed {
        let verb = match file.created {
            true => "wrote",
            false => "edited",
        };
        let _ = writeln!(out, "{verb} {}", paint(Role::Path, &file.path, mode));
    }
    // The claim, named where the reader is already reading what this run
    // wrote. It is not a document, so it is not in `composed`.
    if let Some(claim) = claimed {
        let _ = writeln!(out, "claimed {claim}");
    }

    let _ = writeln!(
        out,
        "\n{}",
        paint(Role::Heading, "what the taxonomy decided", mode)
    );
    let _ = writeln!(out, "  kind {} on the shelf `{}`", plan.kind, plan.shelf);
    if let Some(minting) = &plan.minting {
        let _ = writeln!(
            out,
            "  identifier {} under `{}`, allocation {}",
            minting.id,
            minting.scheme,
            minting.allocation.as_deref().unwrap_or("unstated")
        );
        if let Some(line) = reconciled(minting) {
            let _ = writeln!(out, "    {line}");
        }
    } else {
        let _ = writeln!(
            out,
            "  no identifier: `{}` names no scheme, and no relation may name a document of it",
            plan.kind
        );
    }
    for field in &plan.fields {
        let _ = writeln!(out, "  {} — {}", field.key, field.origin.reason());
    }
    // One line when a name was written, and none when nobody was resolved, so
    // the report of a run outside a git work tree is what it was (#2153).
    if let Some(origin) = drafted_by {
        let _ = writeln!(out, "  drafted_by — {origin}");
    }
    for section in &plan.sections {
        let _ = writeln!(
            out,
            "  section `{}` — the kind requires it",
            section.heading
        );
    }
    for section in &plan.deferred {
        let when: Vec<String> = section
            .condition
            .iter()
            .map(|(facet, value)| format!("`{facet}` is `{value}`"))
            .collect();
        let _ = writeln!(
            out,
            "  section `{}` — owed while {}, so this run did not write it",
            section.heading,
            when.join(" and ")
        );
    }

    if !plan.edges.is_empty() {
        let _ = writeln!(
            out,
            "\n{}",
            paint(Role::Heading, "the edges it proposed", mode)
        );
        for edge in &plan.edges {
            let payer = match edge.created_by.as_str() {
                "agent" => {
                    "so an agent pays for it, and the review of the pull request that carries it \
                     accepts it"
                }
                _ => "so a scaffold pays for it",
            };
            let _ = writeln!(
                out,
                "  {} {} — `created_by: {}`, {payer}",
                edge.relation, edge.target, edge.created_by
            );
            if let Some(anchor) = &edge.anchor {
                let reach = match anchor.matched {
                    Some(1) => "1 entry".to_string(),
                    Some(count) => format!("{count} entries"),
                    None => "what its source withholds".to_string(),
                };
                let _ = writeln!(
                    out,
                    "    the target binds as the anchor `{}`, and it reaches {reach}",
                    anchor.anchor_kind
                );
                // Only a pattern for the consumers binds with no entry.
                if anchor.matched == Some(0) {
                    let _ = writeln!(
                        out,
                        "    it is for the consumers of this corpus, and it matches nothing here"
                    );
                }
                if let Some(owes) = &anchor.owes {
                    let _ = writeln!(out, "    {owes}");
                }
            }
            match (&edge.reciprocal, &edge.owed) {
                (Some(half), _) => {
                    let _ = writeln!(
                        out,
                        "    the far half `{}` went into {}, because reciprocity is required",
                        half.relation,
                        paint(Role::Path, &half.path, mode)
                    );
                }
                (None, Some(owed)) => {
                    let _ = writeln!(
                        out,
                        "    the far half `{}` is owed by {} once this document leaves `{}`, \
                         and `headwater check --fix` writes it then",
                        owed.half.relation,
                        paint(Role::Path, &owed.half.path, mode),
                        owed.until
                    );
                }
                (None, None) if edge.symmetric => {
                    let _ = writeln!(
                        out,
                        "    the relation is symmetric, so this half states the edge from both \
                         ends and {} is not edited",
                        paint(Role::Path, &edge.target_path, mode)
                    );
                }
                (None, None) => {
                    let _ = writeln!(out, "    the relation asks for no far half");
                }
            }
            if let Some(state) = &edge.sets_target_state {
                let _ = writeln!(
                    out,
                    "    the relation sets `{state}` on {}, and this run does not: \
                     `lifecycle.state.not_set_by_edge` reports it once this document has \
                     left its initial state, and `headwater check --fix` writes it",
                    paint(Role::Path, &edge.target_path, mode)
                );
            }
        }
        let _ = writeln!(out, "  no facet of another document moved");
    }

    if !plan.expected.is_empty() {
        let _ = writeln!(
            out,
            "\n{}",
            paint(
                Role::Heading,
                "what this document may also declare, and nobody did",
                mode
            )
        );
        for expected in &plan.expected {
            let _ = writeln!(
                out,
                "  {} to {} — `created_by: {}`",
                expected.relation,
                expected.to.join(", "),
                expected.created_by
            );
        }
    }

    if let Some(language) = &plan.language {
        let _ = writeln!(
            out,
            "\n{}",
            paint(Role::Heading, "what this document's prose answers to", mode)
        );
        let _ = writeln!(
            out,
            "  the `{}` language regime — {}",
            language.regime, language.declared
        );
        if language.mechanically_checked {
            let terms = format!(
                "{} retired term{} this taxonomy names",
                language.retired_terms,
                if language.retired_terms == 1 { "" } else { "s" }
            );
            let checks: Vec<&str> = language.checks.iter().map(|check| check.reads()).collect();
            let reads = match checks.split_last() {
                None => format!("{terms}, and runs no check of the controlled language"),
                Some((only, [])) => format!("{only} mechanically, plus {terms}"),
                Some((last, rest)) => {
                    format!("{} and {last} mechanically, plus {terms}", rest.join(", "))
                }
            };
            let _ = writeln!(out, "  `headwater check` reads {reads}");
        } else {
            let _ = writeln!(
                out,
                "  `headwater check` has no mechanical rule for this pair, and reads none of it"
            );
        }
        if language.voice_forbids.is_empty() {
            let _ = writeln!(out, "  no voice regime forbids a construction here");
        } else {
            let _ = writeln!(
                out,
                "  it also reads for {} forbidden construction{} a voice regime names: {}",
                language.voice_forbids.len(),
                if language.voice_forbids.len() == 1 {
                    ""
                } else {
                    "s"
                },
                language.voice_forbids.join(", ")
            );
        }
        let _ = writeln!(
            out,
            "  it grades no other rule of the controlled language, so a person reads for the rest"
        );
    }

    let assisted = plan.assisted();
    let _ = writeln!(
        out,
        "\n{}",
        paint(Role::Heading, "assisted fraction of this run", mode)
    );
    let _ = writeln!(
        out,
        "  {} of {} — front matter {}/{}, sections {}/{}, identifier {}/{}, edge halves {}/{}",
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
    );
    let _ = writeln!(
        out,
        "  It counts a section heading and never its prose, and it counts one run rather than \
         this corpus. Q4 keeps `created_by` on the relation type, so no reader of a committed \
         corpus can tell a scaffolded edge from a hand-typed one"
    );
    if recorded {
        let _ = writeln!(
            out,
            "  recorded in `{}`, which is where it trends. It names no person and no agent, \
             and `headwater capture` reads it back",
            headwater_scaffold::reading::STORE
        );
    }
    let _ = writeln!(
        out,
        "\nRun `headwater check` over the result. Nothing this verb wrote is exempt from a rule"
    );
    out
}

/// The line of the report that says what the bound of a mint covered, and
/// nothing for a scheme whose pattern carries no sequence (#2433).
///
/// It names the claim stores of the refs where they were read, and the ref
/// that raised the bound where one did, because that is the run in which the
/// number skips. Where no ref was read, it says the bound covered this tree
/// only, and why.
pub fn reconciled(minting: &headwater_scaffold::Minting) -> Option<String> {
    let (over, after) = match minting.coverage.as_ref()? {
        headwater_scaffold::Coverage::Refs { refs, raised_by } => (
            format!(
                "this tree, its identifier claim store and the claim stores of the {refs} \
                 local and remote-tracking refs, read with no network,"
            ),
            format!(
                "{}The refs are as fresh as the last `git fetch`, and a claim that another \
                 worktree has not committed is on none of them",
                match raised_by {
                    Some(reference) => format!("`{reference}` carried the highest claim. "),
                    None => String::new(),
                }
            ),
        ),
        headwater_scaffold::Coverage::TreeOnly { why } => (
            "this tree and its identifier claim store".to_string(),
            format!(
                "The bound covered this tree only, because {why}, so a value that another \
                 branch claimed is not in it"
            ),
        ),
    };
    Some(match minting.reconciled_from {
        Some(highest) => format!(
            "reconciled against {highest}, the highest value that {over} carry between them. \
             {after}"
        ),
        None => format!("reconciled against no value, because {over} carry none. {after}"),
    })
}

/// Where `headwater new` writes, where the taxonomy leaves it open: the three flags
/// [`headwater_scaffold::Place`] reads (#2457, #2349). They are held here, flattened
/// into the verb, so that the shell passes one value and does not grow.
#[derive(clap::Args, Debug, Default, Clone)]
pub struct Placing {
    #[arg(
        long,
        value_name = "name",
        help = "the shelf the document joins, by its name in the taxonomy. Required for a kind \
                that sits on more than one shelf, where a run without it is refused and names \
                each shelf. Refused where the kind does not sit on the shelf named"
    )]
    shelf: Option<String>,
    #[arg(
        long,
        value_name = "path",
        help = "the directory to write into, relative to the root, where the shelf leaves it \
                open. Required on a shelf with a glob before its last segment, such as \
                `docs/modules/*/README.md` or `docs/specifications/*/*.md`. Optional on a shelf \
                whose last segment is a glob, such as `docs/standards/**`, where it must be the \
                shelf's folder or a directory under it. The path that results must match the \
                shelf. Refused on a shelf that is one file"
    )]
    directory: Option<String>,
    #[arg(
        long,
        value_name = "name",
        help = "the file name to write, in place of the slug of the title, on a shelf whose last \
                segment is a glob and that declares no layout, such as `README.md` in a folder \
                per proposal. One path segment that ends in `.md`. Refused on a shelf whose path \
                or layout decides the file name. The command never writes over a file"
    )]
    file_name: Option<String>,
}

impl Placing {
    /// The three flags as the scaffolder reads them.
    pub fn place(&self) -> headwater_scaffold::Place<'_> {
        headwater_scaffold::Place {
            shelf: self.shelf.as_deref(),
            directory: self.directory.as_deref(),
            file_name: self.file_name.as_deref(),
        }
    }
}
