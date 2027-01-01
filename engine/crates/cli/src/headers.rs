// SPDX-License-Identifier: Apache-2.0
//! `headwater infer --headers <folder>`: a header proposed for each existing
//! file that has none (#2785).
//!
//! What a header holds is decided in [`headwater_scaffold::headers`]. This
//! module reads the folder argument, prints the report, and writes every file
//! or none.

use crate::split::{plural, Printed};
use headwater_api::Session;
use headwater_check::paint::visible;
use headwater_scaffold::headers::{Header, Plan};
use headwater_scaffold::tree::{Composed, Reserved};
use std::path::Path;

/// Run the verb over a loaded corpus.
pub fn run(root: &Path, folder: &str, write: bool, loaded: &Session) -> Printed {
    let named = visible(folder).into_owned();
    if let Some(escape) = headwater_resolve::containment::escapes(folder) {
        return Printed::refused(&format!(
            "`--headers` takes a folder relative to the root, and `{named}` is a path {}",
            escape.reason()
        ));
    }
    let folder = normal(folder);
    if !root.join(&folder).is_dir() {
        return Printed::refused(&format!("`{named}` is not a folder of this repository"));
    }

    let held = crate::scaffolding::Held::read(loaded, root);
    let sources = crate::scaffolding::sources(loaded, &held, root);
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|why| format!("it did not open: {why}"))
    };
    let Some(plan) = headwater_scaffold::headers::plan(&sources, &folder, &read) else {
        return Printed::refused(&format!(
            "no declared shelf claims a file under `{named}`, so nothing says what kind its \
             pages are. Declare a shelf for it under `add:` in {}, run \
             `headwater taxonomy resolve`, and run this again",
            headwater_resolve::declared_overlay::Place::of(loaded.consumer.overlay.as_ref())
        ));
    };

    let mut out = report(&plan, &named);
    if let (Err(why), true) = (&held.refs.read, proposes_an_id(&plan)) {
        out.push_str(&format!(
            "\nEach `id` was compared with this tree alone, because the branches of the \
             repository were not read: {}\n",
            visible(why)
        ));
    }
    let count = plan.headers.len();
    if count == 0 {
        out.push_str("\nNothing to write: no file gets a header.\n");
        return Printed::done(out);
    }
    if !write {
        out.push_str(&steps(&plan, "With `--write`"));
        out.push_str(&format!(
            "\n{count} header{} proposed, and nothing was written. Run it again with `--write`.\n",
            plural(count)
        ));
        return Printed::done(out);
    }
    let composed = plan
        .headers
        .iter()
        .map(|header| Composed {
            path: header.path.clone(),
            text: header.text.clone(),
        })
        .collect();
    let written = Reserved::over(root, composed)
        .map_err(|unopened| {
            format!(
                "{} did not open for writing: {}. No file was changed. The run opens \
                 every file before it writes one, so a limit on open files needs a smaller folder",
                visible(&unopened.path),
                visible(&unopened.why)
            )
        })
        .and_then(|reserved| reserved.commit().map_err(|halted| halted.to_string()));
    if let Err(why) = written {
        return Printed::failed(String::new(), format!("headwater: {why}\n"));
    }
    out.push_str(&format!("\nwrote {count} header{}.\n", plural(count)));
    out.push_str(&steps(&plan, "Now"));
    Printed::done(out)
}

/// A folder with its `.`, `..` and empty parts taken out, and `/` between the
/// rest. The caller has refused a path that climbs above the root.
fn normal(folder: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in folder.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn proposes_an_id(plan: &Plan) -> bool {
    plan.headers
        .iter()
        .any(|header| header.values.iter().any(|value| value.key == "id"))
}

fn report(plan: &Plan, folder: &str) -> String {
    let mut out = String::new();
    for header in &plan.headers {
        out.push_str(&one(header));
    }
    if !plan.left.is_empty() {
        out.push_str("files with no header, left as they are\n");
        for (path, why) in &plan.left {
            out.push_str(&format!("  {}: {}\n", visible(path), visible(why)));
        }
        out.push('\n');
    }
    let files = plan.files();
    out.push_str(&format!("{files} page{} under {folder}\n", plural(files)));
    for (count, what) in [
        (plan.headers.len(), "with a proposed header"),
        (plan.typed, "with front matter already, not changed"),
        (plan.left.len(), "left, named above with the reason"),
        (plan.generated, "generated, not changed"),
        (plan.excluded, "excluded, not changed"),
        (plan.unreadable, "that this engine cannot read, not changed"),
    ] {
        if count > 0 {
            out.push_str(&format!("  {count} {what}\n"));
        }
    }
    if !plan.owed.is_empty() {
        out.push_str("\nrequired values, proposed of owed\n");
        for (name, held, of) in &plan.owed {
            out.push_str(&format!("  {} {held} of {of}\n", visible(name)));
        }
    }
    out
}

/// The block of one file, and what it leaves for a person.
fn one(header: &Header) -> String {
    let mut out = format!(
        "{}  kind {}\n",
        visible(&header.path),
        visible(&header.kind)
    );
    // The block holds a title and a summary of the page, which a reader of
    // the report does not always trust (#2442). The write takes
    // `header.text`, so the file gets the characters of the page.
    for line in header.block.lines() {
        out.push_str(&format!("    {}\n", visible(line)));
    }
    if !header.left.is_empty() || header.replaced {
        out.push_str("  for a person\n");
    }
    for (name, why) in &header.left {
        out.push_str(&format!("    {}: {}\n", visible(name), visible(why)));
    }
    if header.replaced {
        out.push_str(
            "    the status line names a replacement, and this run proposes no relation. Write it by \
             hand\n",
        );
    }
    out.push('\n');
    out
}

/// The steps between the headers and a green strict run.
fn steps(plan: &Plan, when: &str) -> String {
    let missing = plan.missing();
    let fails = match missing {
        0 => "can fail".to_string(),
        _ => format!(
            "fails, because {missing} required value{} missing",
            match missing {
                1 => " is",
                _ => "s are",
            }
        ),
    };
    format!(
        "\n{when}, `headwater check --strict` {fails}. A file with no header does not fail it. To \
         finish:\n  1. Review the diff.\n  2. Run `headwater check --fix`, which writes the claim \
         files.\n  3. For each document, read the values, remove each `# proposed` comment, add \
         what is missing, and write `warrant: accepted` and `accepted_by`.\n  4. Or run \
         `headwater infer --write --owner <name>`, which records the missing values as adoption \
         debt.\n"
    )
}
