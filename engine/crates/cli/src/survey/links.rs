// SPDX-License-Identifier: Apache-2.0
//! How `headwater survey` judges one link, row by row of the case table in
//! `docs/interfaces/headwater-survey.md`.
//!
//! The destination is read by `headwater_doc::address`, the reader the link
//! graph and `link.fragment.unresolved` use, so this verb and `headwater
//! check` cannot disagree on what a link says. Where they can differ, they
//! differ one way: a link `check` reports may be "not judged" here, and a link
//! this verb reports is one `check` reports too (#2395).

use headwater_doc::address;
use headwater_doc::Body;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// What is wrong with a broken link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem {
    MissingFile,
    WrongCase,
    BadAddress,
    DeadHeading,
}

impl Problem {
    pub fn name(self) -> &'static str {
        match self {
            Problem::MissingFile => "missing_file",
            Problem::WrongCase => "wrong_case",
            Problem::BadAddress => "bad_address",
            Problem::DeadHeading => "dead_heading",
        }
    }

    /// The rule of `headwater check` that reports the same link.
    pub fn rule(self) -> &'static str {
        match self {
            Problem::DeadHeading => "link.fragment.unresolved",
            _ => "link.path.unresolved",
        }
    }
}

/// The repair a broken link offers, where the engine has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repair {
    /// Exactly one tracked file has the name, in `dir` (empty at the top).
    Nearby { dir: String, destination: String },
    /// A tracked file differs from the destination only in case.
    Spelling(String),
    /// The destination is an address inside a pair of parentheses.
    Parentheses(String),
}

impl Repair {
    /// The value `--json` carries.
    pub fn value(&self) -> &str {
        match self {
            Repair::Nearby { destination, .. }
            | Repair::Spelling(destination)
            | Repair::Parentheses(destination) => destination,
        }
    }
}

/// Why a link is not judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Placeholder,
    Alias,
    SiteAddress,
    Outside,
    SitePage,
    Generated,
    HeadingForm,
    HeadingCase,
    OtherSlug,
    IncludedPage,
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Reason::Placeholder => "placeholder",
            Reason::Alias => "alias",
            Reason::SiteAddress => "site_address",
            Reason::Outside => "outside",
            Reason::SitePage => "site_page",
            Reason::Generated => "generated",
            Reason::HeadingForm => "heading_form",
            Reason::HeadingCase => "heading_case",
            Reason::OtherSlug => "other_slug",
            Reason::IncludedPage => "included_page",
        }
    }

    pub fn sentence(self) -> &'static str {
        match self {
            Reason::Placeholder => "a placeholder, not a path",
            Reason::Alias => "an alias that a build tool resolves",
            Reason::SiteAddress => "an address on a built site",
            Reason::Outside => "it leads out of the repository",
            Reason::SitePage => "a page of a built site",
            Reason::Generated => "a file that a build writes",
            Reason::HeadingForm => "a link to text or to a line, not to a heading",
            Reason::HeadingCase => "the heading differs only in case",
            Reason::OtherSlug => "another tool's spelling of the heading",
            Reason::IncludedPage => "the page pulls in other files",
        }
    }
}

/// The verdict on one link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The link stands. The path is the file or directory it reaches.
    Fine(Option<String>),
    NotJudged(Reason),
    Broken(Problem, Option<Repair>),
}

/// A verdict on the path, or the one question only git can answer.
pub enum Step {
    Done(Verdict),
    /// Rows 11 to 13 wait on whether git ignores this path.
    AskIgnore(String),
}

/// The files of the index, as a link reads them.
#[derive(Default)]
pub struct Tree {
    files: HashSet<String>,
    dirs: HashSet<String>,
    blocked: HashSet<String>,
    lower: HashMap<String, Vec<String>>,
    by_name: HashMap<String, Vec<String>>,
    extensions: HashSet<String>,
}

const MARKDOWN: [&str; 3] = ["md", "mdx", "markdown"];

impl Tree {
    /// `files` are regular tracked files; `blocked` are the symbolic links
    /// and submodules, which a link never passes.
    pub fn new(files: &[String], blocked: &[String]) -> Tree {
        let mut tree = Tree::default();
        tree.dirs.insert(String::new());
        for file in files {
            let mut at = file.as_str();
            while let Some((parent, _)) = at.rsplit_once('/') {
                if !tree.dirs.insert(parent.to_string()) {
                    break;
                }
                at = parent;
            }
            tree.files.insert(file.clone());
            let name = file.rsplit('/').next().unwrap_or(file);
            tree.by_name
                .entry(name.to_string())
                .or_default()
                .push(file.clone());
            if let Some(extension) = extension(name) {
                tree.extensions.insert(extension.to_ascii_lowercase());
            }
        }
        for path in tree.files.iter().chain(tree.dirs.iter()) {
            tree.lower
                .entry(path.to_lowercase())
                .or_default()
                .push(path.clone());
        }
        tree.blocked = blocked.iter().cloned().collect();
        tree
    }

    fn stands(&self, path: &str) -> bool {
        self.files.contains(path) || self.dirs.contains(path)
    }

    pub fn is_dir(&self, path: &str) -> bool {
        self.dirs.contains(path)
    }

    fn passes_blocked(&self, path: &str) -> bool {
        let mut at = path;
        loop {
            if self.blocked.contains(at) {
                return true;
            }
            match at.rsplit_once('/') {
                Some((parent, _)) => at = parent,
                None => return false,
            }
        }
    }
}

/// The extension of a file name, without its dot. A leading dot names a
/// hidden file and not an extension.
fn extension(name: &str) -> Option<&str> {
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty() && !extension.is_empty()).then_some(extension)
}

/// The directory of a path from the top, empty at the top.
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// `relative` read from `dir`, with `.` and `..` taken out. Nothing where it
/// climbs above the top.
pub fn joined(dir: &str, relative: &str) -> Option<String> {
    let mut segments: Vec<&str> = match relative.starts_with('/') {
        true => Vec::new(),
        false => dir.split('/').filter(|s| !s.is_empty()).collect(),
    };
    for segment in relative.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            other => segments.push(other),
        }
    }
    Some(segments.join("/"))
}

/// The path from directory `from` to `to`, both from the top.
pub fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|s| !s.is_empty()).collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out: Vec<&str> = vec![".."; from.len() - shared];
    out.extend(&to[shared..]);
    out.join("/")
}

/// Rows 1 to 10 of the case table for the path of a link on `page`.
///
/// `path` is the destination without its fragment and query, and is not
/// empty. `top` is where the work tree is on disk, for row 11's test of a file
/// that is there and not tracked.
pub fn path_step(tree: &Tree, top: &Path, page: &str, path: &str, destination: &str) -> Step {
    use Reason::*;
    let dir = parent(page);
    let mut readings = vec![path.to_string()];
    readings.extend(address::percent_decoded(path));
    // Row 1: it stands.
    for reading in &readings {
        if let Some(at) = joined(dir, reading) {
            if tree.stands(&at) && !tree.passes_blocked(&at) {
                return Step::Done(Verdict::Fine(Some(at)));
            }
        }
    }
    // Row 2: an address with no scheme a browser reads.
    if destination.contains("://") {
        let repair = destination
            .strip_prefix('(')
            .and_then(|inner| inner.strip_suffix(')'))
            .map(|inner| Repair::Parentheses(inner.to_string()));
        return Step::Done(Verdict::Broken(Problem::BadAddress, repair));
    }
    let not = |reason| Step::Done(Verdict::NotJudged(reason));
    // Row 3: a placeholder.
    if destination.contains(['{', '}', '<', '>', '$', '*']) || destination.contains("...") {
        return not(Placeholder);
    }
    // Row 4: an alias.
    if path.starts_with(['@', '~']) {
        return not(Alias);
    }
    // Row 5: an address from the top of a built site.
    if path.starts_with('/') {
        return not(SiteAddress);
    }
    // Row 6: it climbs out, or passes a symbolic link or a submodule.
    let resolved: Vec<Option<String>> = readings.iter().map(|r| joined(dir, r)).collect();
    if resolved
        .iter()
        .any(|at| at.as_ref().is_none_or(|at| tree.passes_blocked(at)))
    {
        return not(Outside);
    }
    // Row 7: it stands from a directory between the page and the top, and not
    // from the top itself.
    if !path.starts_with('.') {
        let mut at = dir;
        while let Some((up, _)) = at.rsplit_once('/') {
            if readings
                .iter()
                .any(|r| joined(up, r).is_some_and(|p| tree.stands(&p)))
            {
                return not(SiteAddress);
            }
            at = up;
        }
    }
    // Row 8: a page of a built site, written without its file's ending.
    for suffix in [
        ".md",
        ".mdx",
        ".markdown",
        "/index.md",
        "/index.mdx",
        "/README.md",
    ] {
        if readings
            .iter()
            .any(|r| joined(dir, &format!("{r}{suffix}")).is_some_and(|p| tree.stands(&p)))
        {
            return not(SitePage);
        }
    }
    // Row 9: the shape of a site's page.
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let lower = name.to_ascii_lowercase();
    if path.ends_with('/')
        || extension(name).is_none()
        || [".html", ".htm", ".php", ".aspx"]
            .iter()
            .any(|ending| lower.ends_with(ending))
    {
        return not(SitePage);
    }
    // Row 10: an extension no tracked file has, so a build writes it.
    let ext = extension(name).unwrap_or("").to_ascii_lowercase();
    if !MARKDOWN.contains(&ext.as_str()) && !tree.extensions.contains(&ext) {
        return not(Generated);
    }
    // Row 11, the half that needs no git: on disk and not tracked.
    let at = resolved.into_iter().flatten().next().unwrap_or_default();
    if on_disk(top, &at) {
        return not(Generated);
    }
    Step::AskIgnore(at)
}

/// Whether `at` is on disk under `top` with exactly this spelling. A
/// filesystem that ignores case, such as NTFS or APFS, finds `GUIDE.md` when
/// only `guide.md` is there, so each name is compared with the entries of the
/// directory that holds it.
fn on_disk(top: &Path, at: &str) -> bool {
    if top.join(at).symlink_metadata().is_err() {
        return false;
    }
    let mut dir = top.to_path_buf();
    for name in at.split('/').filter(|name| !name.is_empty()) {
        let spelled = std::fs::read_dir(&dir).is_ok_and(|mut entries| {
            entries.any(|entry| entry.is_ok_and(|entry| entry.file_name() == name))
        });
        if !spelled {
            return false;
        }
        dir.push(name);
    }
    true
}

/// Rows 11 to 13, once git has said whether it ignores `at`.
pub fn path_finish(tree: &Tree, page: &str, at: &str, ignored: bool) -> Verdict {
    if ignored {
        return Verdict::NotJudged(Reason::Generated);
    }
    let dir = parent(page);
    // Row 12: one tracked path differs only in case.
    if let Some([real]) = tree.lower.get(&at.to_lowercase()).map(Vec::as_slice) {
        return Verdict::Broken(
            Problem::WrongCase,
            Some(Repair::Spelling(relative(dir, real))),
        );
    }
    // Row 13: missing, with the one file of that name where there is one.
    let name = at.rsplit('/').next().unwrap_or(at);
    let repair = match tree.by_name.get(name).map(Vec::as_slice) {
        Some([only]) => Some(Repair::Nearby {
            dir: parent(only).to_string(),
            destination: relative(dir, only),
        }),
        _ => None,
    };
    Verdict::Broken(Problem::MissingFile, repair)
}

/// What a page offers a heading link.
#[derive(Default)]
pub struct Anchors {
    exact: HashSet<String>,
    lower: HashSet<String>,
    folded: HashSet<String>,
    /// The page pulls in another file, is named `_*`, or is MDX with a
    /// component, so its headings are not all in its own text.
    open: bool,
    readme: bool,
}

const INCLUDES: [&str; 6] = ["@include", "{% include", "{{<", "{{%", "--8<--", "{!"];

impl Anchors {
    pub fn of(path: &str, source: &str, body: &Body) -> Anchors {
        let mut exact: HashSet<String> = address::anchors(body).into_iter().collect();
        for heading in body.headings() {
            let text = heading.text();
            let bare = without_tags(&text);
            exact.insert(address::slug(&bare));
            if let Some(explicit) = heading.explicit_id() {
                exact.insert(address::slug(&explicit.text));
                exact.insert(address::slug(&without_tags(&explicit.text)));
            }
            // `{#id .class}` and `{: #id }`, which `check` does not read.
            if let Some(open) = text.rfind('{') {
                let group = text[open + 1..].trim_end();
                if let Some(group) = group.strip_suffix('}') {
                    for token in group.trim_start_matches(':').split_whitespace() {
                        if let Some(id) = token.strip_prefix('#') {
                            exact.insert(id.to_string());
                        }
                    }
                    exact.insert(address::slug(&without_tags(&text[..open])));
                }
            }
        }
        for value in attribute_values(source) {
            exact.insert(value);
        }
        for text in raw_headings(source) {
            exact.insert(address::slug(&without_tags(&text)));
        }
        let lower = exact.iter().map(|a| a.to_lowercase()).collect();
        let folded = exact.iter().map(|a| fold(a)).collect();
        let name = path.rsplit('/').next().unwrap_or(path);
        let mdx_component = path.ends_with(".mdx")
            && source
                .as_bytes()
                .windows(2)
                .any(|w| w[0] == b'<' && w[1].is_ascii_uppercase());
        let imports_markdown = source.lines().any(|line| {
            line.starts_with("import ")
                && (line.contains(".md'")
                    || line.contains(".md\"")
                    || line.contains(".mdx'")
                    || line.contains(".mdx\""))
        });
        Anchors {
            exact,
            lower,
            folded,
            open: name.starts_with('_')
                || mdx_component
                || imports_markdown
                || INCLUDES.iter().any(|marker| source.contains(marker)),
            readme: name.to_ascii_lowercase().starts_with("readme."),
        }
    }

    /// The verdict on `#fragment` against this page.
    pub fn judge(&self, fragment: &str) -> Verdict {
        let mut readings = vec![fragment.to_string()];
        readings.extend(address::percent_decoded(fragment));
        let with_prefix: Vec<String> = readings
            .iter()
            .filter_map(|r| r.strip_prefix("user-content-").map(str::to_string))
            .collect();
        readings.extend(with_prefix);
        if fragment.is_empty()
            || fragment == "top"
            || (self.readme && fragment == "readme")
            || readings.iter().any(|r| self.exact.contains(r))
        {
            return Verdict::Fine(None);
        }
        let line = fragment
            .strip_prefix('L')
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
        if fragment.starts_with(":~:")
            || fragment.starts_with('/')
            || fragment.contains('=')
            || line
        {
            return Verdict::NotJudged(Reason::HeadingForm);
        }
        if self.open {
            return Verdict::NotJudged(Reason::IncludedPage);
        }
        if readings
            .iter()
            .any(|r| self.lower.contains(&r.to_lowercase()))
        {
            return Verdict::NotJudged(Reason::HeadingCase);
        }
        if readings.iter().any(|r| self.folded.contains(&fold(r))) {
            return Verdict::NotJudged(Reason::OtherSlug);
        }
        Verdict::Broken(Problem::DeadHeading, None)
    }
}

/// Letters and digits, in lower case: the part of a heading every tool's slug
/// keeps.
fn fold(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The text with every `<...>` tag and HTML comment taken out.
fn without_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        let close = match after.starts_with("<!--") {
            true => after.find("-->").map(|at| at + 3),
            false => after.find('>').map(|at| at + 1),
        };
        match close {
            Some(close) => rest = &after[close..],
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Each value of an `id=` or a `name=` attribute in the page, quoted with
/// `"` or `'`, or in JSX braces around a quoted string.
fn attribute_values(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["id=", "name="] {
        let mut from = 0;
        while let Some(found) = source[from..].find(key) {
            let at = from + found;
            from = at + key.len();
            let before = source[..at].chars().next_back();
            if !before.is_some_and(char::is_whitespace) {
                continue;
            }
            let value = source[from..].trim_start_matches('{');
            let Some(quote) = value.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                continue;
            };
            if let Some(end) = value[1..].find(quote) {
                out.push(value[1..1 + end].to_string());
            }
        }
    }
    out
}

/// The text of each raw `<h1>` to `<h6>` element in the page.
fn raw_headings(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lower = source.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower[from..].find("<h") {
        let at = from + found;
        from = at + 2;
        let level = lower.as_bytes().get(at + 2).copied();
        if !level.is_some_and(|b| (b'1'..=b'6').contains(&b)) {
            continue;
        }
        let Some(open_end) = lower[at..].find('>').map(|x| at + x + 1) else {
            continue;
        };
        let close = format!("</h{}", level.map(char::from).unwrap_or('1'));
        if let Some(end) = lower[open_end..].find(&close) {
            out.push(source[open_end..open_end + end].to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_joined_and_never_climbs_past_the_top() {
        assert_eq!(
            joined("docs/adr", "../../CONTRIBUTING.md").as_deref(),
            Some("CONTRIBUTING.md")
        );
        assert_eq!(joined("docs", "/a/b.md").as_deref(), Some("a/b.md"));
        assert_eq!(joined("docs", "../../x.md"), None);
        assert_eq!(
            relative("docs/adr", "CONTRIBUTING.md"),
            "../../CONTRIBUTING.md"
        );
        assert_eq!(relative("docs", "docs/a/b.md"), "a/b.md");
    }

    #[test]
    fn tags_and_comments_leave_the_heading_text() {
        assert_eq!(without_tags("Foo <a name=\"x\"></a>"), "Foo ");
        assert_eq!(without_tags("A <!-- note --> B"), "A  B");
    }

    #[test]
    fn an_attribute_value_is_read_in_three_quotings() {
        let values =
            attribute_values("<a id=\"one\"></a> <div id='two'/> <X id={\"three\"}/> grid=\"no\"");
        assert_eq!(values, vec!["one", "two", "three"]);
    }

    /// A filesystem that ignores case finds `GUIDE.md` and `DOCS/guide.md`
    /// when only `docs/guide.md` is there. Neither is on disk as spelled.
    #[test]
    fn a_path_is_on_disk_only_as_it_is_spelled() {
        /// Removes the scratch tree when the test ends, failed or not.
        struct Scratch(std::path::PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let scratch = Scratch(
            std::env::temp_dir().join(format!("headwater-survey-on-disk-{}", std::process::id())),
        );
        let top = &scratch.0;
        std::fs::create_dir_all(top.join("docs")).unwrap();
        std::fs::write(top.join("docs/guide.md"), "# Guide\n").unwrap();
        assert!(on_disk(top, "docs/guide.md"));
        assert!(!on_disk(top, "docs/GUIDE.md"));
        assert!(!on_disk(top, "DOCS/guide.md"));
        assert!(!on_disk(top, "docs/missing.md"));
    }
}
