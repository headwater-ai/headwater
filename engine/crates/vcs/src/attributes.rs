// SPDX-License-Identifier: Apache-2.0
//! What `headwater init --git` reads and appends in `.gitattributes`, apart
//! from the merge lines `main.rs` still writes.
//!
//! [`append_eol_line`] is the line that makes every clone check out the files
//! under `.headwater/` with LF line ends (#2224). [`root_names`] is the reader
//! the step falls back to where no git repository answers.

use std::path::Path;

/// The line [`append_eol_line`] appends to the root `.gitattributes`.
///
/// `eol=lf` makes git store each file under `.headwater/` with LF line ends
/// and check it out with LF in every clone, whatever its `core.autocrlf` says.
/// The engine reads CRLF as LF where it hashes a lock source, but a clone that
/// holds LF bytes needs no fold, and a person who opens the lock sees the
/// bytes the writer wrote.
pub const EOL_LINE: &str = ".headwater/** eol=lf";

/// The comment above [`EOL_LINE`], which says who wrote it and why.
const EOL_HEADER: &str = "# Written by `headwater init --git`. Every clone checks out the files under\n\
                          # .headwater/ with LF line ends, whatever its core.autocrlf says, so the lock\n\
                          # and its sources hold the same bytes in each clone.\n";

/// The files under `.headwater/` the step asks git about. A line that sets
/// `eol` for any one of them is a line [`EOL_LINE`] would override, because git
/// obeys the later of two lines for a path.
const EOL_PROBES: [&str; 3] = [
    ".headwater/taxonomy.lock",
    ".headwater/taxonomy.yml",
    ".headwater/overlay.yml",
];

/// Append [`EOL_LINE`] to the `.gitattributes` of `root`, where no line yet
/// sets `eol` for a file under `.headwater/`.
///
/// **It appends and never rewrites.** Every line of the file is kept byte for
/// byte, and a second run writes nothing, because the line it wrote is then
/// the line that sets `eol`.
///
/// "Sets" is git's answer, by [`crate::names_attribute`]: a line in any
/// attributes file, by any pattern, in any form, `!eol` included. Where no
/// repository answers, the root file and `.headwater/.gitattributes` are read
/// by hand with [`root_names`]. Where a repository does not answer, nothing is
/// written and the reason is the error, so a missing answer is never read as
/// "no line".
///
/// `Ok` carries the one line the step prints. `Err` carries the reason it
/// wrote nothing, and the step exits 1 on it.
pub fn append_eol_line(root: &Path) -> Result<String, String> {
    let probes: Vec<String> = EOL_PROBES.iter().map(|path| path.to_string()).collect();
    let named = match crate::names_attribute(root, &probes, "eol") {
        Some(Ok(answers)) => answers
            .into_iter()
            .find(|(_, named)| *named)
            .map(|(path, _)| path),
        Some(Err(reason)) => {
            return Err(format!(
                "wrote no `{EOL_LINE}` line, because git did not say whether a line already \
                 sets eol under .headwater/: {reason}"
            ));
        }
        None => probes.into_iter().find(|path| {
            root_names(root, path, "eol")
                || path
                    .strip_prefix(".headwater/")
                    .is_some_and(|below| root_names(&root.join(".headwater"), below, "eol"))
        }),
    };
    if let Some(path) = named {
        return Ok(format!(
            "a line already sets eol for {path}, so the step wrote no `{EOL_LINE}` line"
        ));
    }
    let attributes = root.join(".gitattributes");
    let mut text = match std::fs::read_to_string(&attributes) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("cannot read .gitattributes: {error}")),
    };
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(EOL_HEADER);
    text.push_str(EOL_LINE);
    text.push('\n');
    std::fs::write(&attributes, text)
        .map_err(|error| format!("cannot write .gitattributes: {error}"))?;
    Ok(format!(
        "appended `{EOL_LINE}` to .gitattributes, so every clone checks out .headwater/ with LF \
         line ends"
    ))
}

/// Whether a line of `dir/.gitattributes` may name `attribute` for `path`,
/// read without git. `path` is relative to `dir`.
///
/// A literal line for the path counts in any form: `attr`, `-attr`, `!attr`
/// and `attr=<value>`, and `binary` for `merge`, `text` and `diff`, which it
/// unsets. A line whose pattern carries a glob character and names the
/// attribute counts too, because this reader expands no pattern and a line it
/// cannot rule out is one the step must not override.
pub fn root_names(dir: &Path, path: &str, attribute: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(dir.join(".gitattributes")) else {
        return false;
    };
    text.lines()
        .map(|line| line.trim().trim_start_matches('\u{feff}'))
        .filter(|line| !line.starts_with('#'))
        .any(|line| {
            let mut fields = line.split_whitespace();
            let Some(pattern) = fields.next() else {
                return false;
            };
            let names = fields.any(|field| {
                let name = field.trim_start_matches(['-', '!']);
                name == attribute
                    || field
                        .strip_prefix(attribute)
                        .is_some_and(|rest| rest.starts_with('='))
                    || (field == "binary" && matches!(attribute, "merge" | "text" | "diff"))
            });
            let pattern = pattern.trim_start_matches('/');
            names && (pattern == path || pattern.contains(['*', '?', '[', '\\', '"']))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch directory keyed on the case name, because cargo runs the
    /// cases of one target as threads of one process. It is removed when the
    /// value drops, on a panic too (#2164).
    struct Scratch(std::path::PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn scratch(label: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "headwater-vcs-attributes-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch directory is made");
        Scratch(dir)
    }

    /// Each form of a line the reader cannot rule out names the attribute,
    /// and a line for another attribute or another literal path does not.
    #[test]
    fn the_reader_counts_every_form_and_every_glob_and_nothing_else() {
        let dir = scratch("forms");
        let rows: [(&str, &str, &str, bool); 11] = [
            ("a.lock eol=lf", "a.lock", "eol", true),
            ("a.lock -eol", "a.lock", "eol", true),
            ("a.lock !eol", "a.lock", "eol", true),
            ("/a.lock eol", "a.lock", "eol", true),
            ("*.yml eol=crlf", "a.lock", "eol", true),
            ("a.lock text", "a.lock", "eol", false),
            ("a.lock eolx=1", "a.lock", "eol", false),
            ("b.lock eol=lf", "a.lock", "eol", false),
            ("# a.lock eol=lf", "a.lock", "eol", false),
            ("a.lock binary", "a.lock", "merge", true),
            ("a.lock binary", "a.lock", "eol", false),
        ];
        let mut wrong = Vec::new();
        for (line, path, attribute, expected) in rows {
            std::fs::write(dir.join(".gitattributes"), format!("{line}\n")).expect("writes");
            if root_names(&dir, path, attribute) != expected {
                wrong.push(format!(
                    "{line:?} for {path} {attribute}: expected {expected}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// With no repository to ask, the step appends the line once, keeps the
    /// file's own lines and a missing final newline, and writes nothing on a
    /// second run, nor where a nested file under `.headwater/` sets `eol`.
    #[test]
    fn outside_a_repository_the_line_is_appended_once() {
        let dir = scratch("outside");
        // A `.git` file that is not a gitfile ends git's search with no
        // repository, so the hand reader answers even inside a work tree.
        std::fs::write(dir.join(".git"), "not a gitfile\n").expect("writes");
        std::fs::write(dir.join(".gitattributes"), "*.png binary").expect("writes");
        let first = append_eol_line(&dir);
        let text = std::fs::read_to_string(dir.join(".gitattributes")).expect("reads");
        let second = append_eol_line(&dir);
        let again = std::fs::read_to_string(dir.join(".gitattributes")).expect("reads");

        let nested = scratch("outside-nested");
        std::fs::write(nested.join(".git"), "not a gitfile\n").expect("writes");
        std::fs::create_dir_all(nested.join(".headwater")).expect("made");
        std::fs::write(nested.join(".headwater/.gitattributes"), "* eol=crlf\n").expect("writes");
        let held = append_eol_line(&nested);
        let absent = nested.join(".gitattributes").exists();

        assert!(
            first.is_ok_and(|said| said.contains(EOL_LINE)),
            "the first run appends"
        );
        assert!(
            text.starts_with("*.png binary\n\n#") && text.ends_with(&format!("{EOL_LINE}\n")),
            "the file's line is kept and the line comes last:\n{text}"
        );
        assert!(second.is_ok(), "a second run is no failure");
        assert_eq!(again, text, "a second run writes nothing");
        assert!(
            held.is_ok() && !absent,
            "a nested eol line holds the step back"
        );
    }
}
