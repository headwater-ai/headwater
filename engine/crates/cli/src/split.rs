// SPDX-License-Identifier: Apache-2.0
//! `headwater split`: one register in, one document per entry out (#2281).
//!
//! The verb in `main.rs` is one dispatch arm. The parse of the flags into a
//! request, the plan, the report and the write live here and in
//! [`headwater_scaffold::split`], so the shell does not grow and a test reads
//! the request without a process.

use headwater_api::Session;
use headwater_check::Date;
use headwater_scaffold::split::{Ask, Fate, Shape};
use std::path::{Path, PathBuf};

/// The flags of `headwater split`.
#[derive(clap::Args, Debug)]
pub struct SplitArgs {
    #[arg(
        value_name = "file",
        help = "the register to split: a Markdown file that holds one pipe table, or headed \
                sections at one level. A relative path is read from the root. It is never \
                changed"
    )]
    pub file: PathBuf,
    #[arg(
        long,
        value_name = "kind",
        help = "the kind every new document has. Each one is placed and given front matter as \
                `headwater new <kind>` would place it"
    )]
    pub kind: String,
    #[arg(
        long,
        value_name = "level",
        help = "split headed sections rather than a table: one document per heading at this \
                level, 2 for `##`. The body of each document is the section's text without its \
                heading line, byte for byte apart from the links the split writes again so \
                that they reach the same target"
    )]
    pub heading: Option<usize>,
    #[arg(
        long = "heading-id",
        help = "with `--heading`, the first word of each heading is the entry's identifier and \
                the rest is its title"
    )]
    pub heading_id: bool,
    #[arg(
        long,
        value_name = "path",
        help = "the one directory every document of the run is written into, relative to the \
                root, where the shelf leaves it open, as for `headwater new`. Required on a \
                shelf with a glob before its last segment, such as `docs/specifications/*/*.md`. \
                Optional on a shelf whose last segment is a glob, such as `docs/standards/**`, \
                where it must be the shelf's folder or a directory under it. The path that \
                results must match the shelf. Refused on a shelf that is one file"
    )]
    pub directory: Option<String>,
    #[arg(
        long,
        value_name = "column",
        help = "the header of the table's identifier column. An identifier the kind's scheme \
                admits is kept, and any other is kept as a former identifier beside a minted one"
    )]
    pub id: Option<String>,
    #[arg(
        long,
        value_name = "column",
        help = "the header of the table's title column. Required for a table"
    )]
    pub title: Option<String>,
    #[arg(
        long,
        value_name = "column=facet",
        help = "write a column's cell as the value of a front matter facet. Repeat it for each \
                column. Two columns that map to one facet are refused. A column that no flag maps is refused rather than dropped"
    )]
    pub field: Vec<String>,
    #[arg(
        long,
        value_name = "column",
        help = "write a column's cell as body text under a heading of the column's name. A \
                heading the kind requires is filled from the column of that name"
    )]
    pub section: Vec<String>,
    #[arg(
        long,
        help = "mint an identifier, through the claim store, for an entry that carries none. \
                Without it such an entry is refused"
    )]
    pub mint: bool,
    #[arg(
        long,
        help = "create the documents and their claims, every one or none. Without it the plan \
                is printed and nothing is written"
    )]
    pub write: bool,
    #[arg(
        long = "drafted-by",
        value_name = "name",
        help = "who drafted the documents, written as `drafted_by` under `provenance`. \
                Nothing is written without it"
    )]
    pub drafted_by: Option<String>,
    #[arg(
        long,
        value_name = "date",
        value_parser = crate::a_date,
        help = "the date the documents are stamped with, as `YYYY-MM-DD`. Defaults to today's \
                date in UTC"
    )]
    pub now: Option<Date>,
}

/// Run the verb over a loaded corpus.
pub fn run(root: &Path, args: &SplitArgs, loaded: &Session) -> Printed {
    let at = match args.file.is_absolute() {
        true => args.file.clone(),
        false => root.join(&args.file),
    };
    let file = args.file.to_string_lossy().replace('\\', "/");
    let text = match std::fs::read_to_string(&at) {
        Ok(text) => text,
        Err(error) => return Printed::refused(&format!("{file} could not be read: {error}")),
    };
    let Some(now) = args
        .now
        .or_else(|| headwater_check::Context::from_system_clock().map(|context| context.now()))
    else {
        return Printed::refused(
            "the host clock is before the epoch, and this engine will not guess a date",
        );
    };
    let mut fields = Vec::new();
    for mapping in &args.field {
        match mapping.split_once('=') {
            Some((column, facet)) if !column.is_empty() && !facet.is_empty() => {
                fields.push((column.to_string(), facet.to_string()));
            }
            _ => {
                return Printed::refused(&format!(
                    "`--field {mapping}` is not `column=facet`, so it names no facet to write"
                ))
            }
        }
    }
    let shape = match (args.heading, args.title.as_deref()) {
        (Some(level), None)
            if args.id.is_none() && fields.is_empty() && args.section.is_empty() =>
        {
            Shape::Blocks {
                level,
                heading_id: args.heading_id,
            }
        }
        (Some(_), _) => {
            return Printed::refused(
                "`--heading` splits headed sections, and `--title`, `--id`, `--field` and \
                 `--section` name the columns of a table. Pass one shape",
            )
        }
        (None, Some(title)) if !args.heading_id => Shape::Table {
            id: args.id.as_deref(),
            title,
            fields: &fields,
            sections: &args.section,
        },
        (None, _) => {
            return Printed::refused(
                "a table split takes `--title <column>`, and a split of headed sections takes \
                 `--heading <level>`",
            )
        }
    };

    let held = crate::scaffolding::Held::read(loaded, root);
    let sources = crate::scaffolding::sources(loaded, &held, root);
    let ask = Ask {
        file: &file,
        text: &text,
        kind: &args.kind,
        shape,
        mint: args.mint,
        now,
        drafted_by: args.drafted_by.as_deref(),
        directory: args.directory.as_deref(),
        sites: &loaded.graph.sites,
    };
    let split = match headwater_scaffold::split::plan(&sources, &ask) {
        Ok(split) => split,
        Err(refused) => {
            let mut err = format!(
                "headwater: nothing was split, and {} of {file} could not be:\n",
                match refused.len() {
                    1 => "1 part".to_string(),
                    n => format!("{n} parts"),
                }
            );
            for refusal in &refused {
                err.push_str(&format!("  {refusal}\n"));
            }
            return Printed::failed(String::new(), err);
        }
    };
    let mut out = split.render();
    let pending = split.pending();
    let already = split.entries.len() - pending;
    if pending == 0 {
        out.push_str("\nNothing to write: every entry already has its document.\n");
        return Printed::done(out);
    }
    if !args.write {
        out.push_str(&format!(
            "\n{pending} document{} to write, {already} already split, and nothing was written. \
             Run it again with `--write`.\n",
            plural(pending)
        ));
        return Printed::done(out);
    }
    if let Err(unmade) = headwater_scaffold::split::write(root, &split) {
        return Printed::failed(
            out,
            format!(
                "headwater: the split stopped, and nothing it planned stays written\n  {unmade}\n"
            ),
        );
    }
    let claims = split
        .entries
        .iter()
        .filter(|entry| entry.fate == Fate::New && entry.claim.is_some())
        .count();
    out.push_str(&format!(
        "\nwrote {pending} document{} and {claims} claim{}. {file} is unchanged: replace its \
         entries with links to the new documents, or remove it, in the same change.\n",
        plural(pending),
        plural(claims)
    ));
    Printed::done(out)
}

/// What a run of the verb prints on each stream, and whether it succeeded.
/// The library prints nothing, and the shell writes these through the one
/// writer that never panics on a full stream.
pub struct Printed {
    pub out: String,
    pub err: String,
    pub ok: bool,
}

impl Printed {
    pub(crate) fn done(out: String) -> Printed {
        Printed {
            out,
            err: String::new(),
            ok: true,
        }
    }

    pub(crate) fn failed(out: String, err: String) -> Printed {
        Printed {
            out,
            err,
            ok: false,
        }
    }

    pub(crate) fn refused(message: &str) -> Printed {
        Printed::failed(String::new(), format!("headwater: {message}\n"))
    }
}

pub(crate) fn plural(count: usize) -> &'static str {
    match count {
        1 => "",
        _ => "s",
    }
}
