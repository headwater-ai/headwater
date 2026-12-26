// SPDX-License-Identifier: Apache-2.0
//! `headwater survey`: the broken links of any git repository, with no setup,
//! and nothing written (#2395, HW-DR-0173).
//!
//! The verb in `main.rs` is one dispatch arm. It reads no lock, no overlay and
//! no taxonomy, so a repository that has never used Headwater and one whose
//! setup is broken both get the same report. The contract is
//! `docs/interfaces/headwater-survey.md`, and its case table is the order of
//! [`links::path_step`].

pub mod links;
pub mod records;
pub mod statements;

use crate::split::Printed;
use headwater_census::Pattern;
use headwater_check::paint::visible;
use headwater_doc::address;
use headwater_vcs::tracked::{self, Mode, Unlisted};
use links::{Anchors, Problem, Reason, Repair, Step, Tree, Verdict};
use records::OneSided;
use statements::Way;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

/// The flags of `headwater survey`.
#[derive(clap::Args, Debug)]
pub struct SurveyArgs {
    #[arg(
        long,
        value_name = "glob",
        help = "do not read the Markdown files this pattern matches, from the top of the \
                repository. Repeat it for each pattern. A file left unread still counts as the \
                target of a link"
    )]
    pub exclude: Vec<String>,
    #[arg(
        long,
        help = "print every finding and every replacement with no limit, the findings in templates and test files, \
                and each link this command cannot judge with the reason"
    )]
    pub all: bool,
    #[arg(
        long,
        help = "print one JSON object on standard output in place of the text. It holds every \
                finding, every link not judged and the counts, and no limit applies"
    )]
    pub json: bool,
}

/// The largest file this verb opens.
const LARGEST: u64 = 8 * 1024 * 1024;

const MARKDOWN: [&str; 3] = [".md", ".mdx", ".markdown"];

/// The directory names whose files are templates and test files.
const SET_ASIDE: [&str; 14] = [
    "template",
    "templates",
    "_templates",
    "fixture",
    "fixtures",
    "__fixtures__",
    "testdata",
    "test-data",
    "test",
    "tests",
    "__tests__",
    "node_modules",
    "vendor",
    "third_party",
];

/// Whether a path is a template or a test file, whose findings the default
/// text leaves out.
pub fn set_aside(path: &str) -> bool {
    let lower = path.to_lowercase();
    let mut segments: Vec<&str> = lower.split('/').collect();
    let name = segments.pop().unwrap_or("");
    let dirs = segments.iter().any(|dir| {
        SET_ASIDE.contains(dir) || dir.ends_with("-tests") || dir.ends_with("-fixtures")
    });
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let words: Vec<&str> = stem
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    dirs || words.first() == Some(&"template") || words.last() == Some(&"template")
}

/// One finding.
struct Finding {
    path: String,
    line: usize,
    column: usize,
    destination: String,
    problem: Problem,
    repair: Option<Repair>,
    /// The fragment and the page it was looked for in, for a dead heading.
    heading: Option<(String, String)>,
    left_out: bool,
}

/// One link not judged.
struct Unjudged {
    path: String,
    line: usize,
    destination: String,
    reason: Reason,
}

/// A page that was read.
///
/// Only the links and what the page says of a replacement stay, and the text
/// only of a decision record: the blocks of 2,249 pages held half a gigabyte
/// on backstage.
struct Page {
    path: String,
    links: Vec<headwater_doc::Link>,
    /// The text, for a page whose name is a decision record's.
    source: Option<String>,
    said: statements::Said,
}

/// Run the survey of the repository that holds `root`.
pub fn run(root: &Path, args: &SurveyArgs) -> Printed {
    let shown_root = visible(&root.display().to_string()).into_owned();
    let refuse = |err: String| Printed {
        out: String::new(),
        err: format!("headwater: {err}\n"),
        ok: false,
    };
    let (top, entries) = match tracked::tracked(root) {
        Ok(listed) => listed,
        Err(Unlisted::NotARepository) => {
            return refuse(format!(
                "{shown_root} is not inside a git repository, and `headwater survey` reads the \
                 files that git tracks. Run it inside a clone"
            ))
        }
        Err(Unlisted::NoGit(why)) => {
            return refuse(format!(
                "git did not run ({}), and `headwater survey` reads the files that git tracks. \
                 Install git and run it again",
                visible(&why)
            ))
        }
        Err(Unlisted::Refused(said)) => {
            return refuse(format!(
                "git refused to read the repository that holds {shown_root}: {}",
                visible(&said)
            ))
        }
    };
    let excludes: Vec<Pattern> = args.exclude.iter().map(|p| Pattern::new(p)).collect();
    let files: Vec<String> = entries
        .iter()
        .filter(|e| e.mode == Mode::File)
        .map(|e| e.path.clone())
        .collect();
    let blocked: Vec<String> = entries
        .iter()
        .filter(|e| e.mode != Mode::File)
        .map(|e| e.path.clone())
        .collect();
    let tree = Tree::new(&files, &blocked);

    let mut excluded: Vec<String> = Vec::new();
    let mut not_read: Vec<(String, &'static str)> = Vec::new();
    let mut pages: Vec<Page> = Vec::new();
    let mut anchors: HashMap<String, Anchors> = HashMap::new();
    for path in &files {
        let lower = path.to_lowercase();
        if !MARKDOWN.iter().any(|ending| lower.ends_with(ending)) {
            continue;
        }
        if excludes.iter().any(|pattern| pattern.matches(path)) {
            excluded.push(path.clone());
            continue;
        }
        match read(&top, path) {
            Ok(source) => {
                let split = headwater_doc::split::split(&source).ok();
                let body = match &split {
                    Some(split) => {
                        headwater_doc::body::scan(&source, split.body, split.body_offset)
                    }
                    None => headwater_doc::body::scan(&source, &source, 0),
                };
                let record = records::number(path).is_some();
                let said = statements::read(&source, split.as_ref(), &body, record, |link| {
                    stands_on(&tree, &top, path, link)
                });
                anchors.insert(path.clone(), Anchors::of(path, &source, &body));
                pages.push(Page {
                    path: path.clone(),
                    links: body.links,
                    source: record.then_some(source),
                    said,
                });
            }
            Err(why) => not_read.push((path.clone(), why)),
        }
    }

    let mut counts = Counts::default();
    let mut findings: Vec<Finding> = Vec::new();
    let mut unjudged: Vec<Unjudged> = Vec::new();
    // Links whose verdict waits on git's ignore rules: (page, at, link index).
    let mut asks: Vec<(usize, String, usize)> = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        let left_out = set_aside(&page.path);
        for (at, link) in page.links.iter().enumerate() {
            if link.image {
                counts.images += 1;
                continue;
            }
            if address::leaves(&link.destination, link.form) {
                counts.web += 1;
                continue;
            }
            if link.quoted || link.text.starts_with('^') {
                continue;
            }
            counts.inside += 1;
            let (path, fragment) = address::split_fragment(&link.destination);
            let verdict = if path.is_empty() {
                judge_heading(&anchors, &tree, &page.path, fragment.as_deref())
            } else {
                match links::path_step(&tree, &top, &page.path, path, &link.destination) {
                    Step::Done(Verdict::Fine(Some(target))) => {
                        judge_heading(&anchors, &tree, &target, fragment.as_deref())
                    }
                    Step::Done(verdict) => (verdict, None),
                    Step::AskIgnore(target) => {
                        asks.push((index, target, at));
                        continue;
                    }
                }
            };
            record(&mut findings, &mut unjudged, page, at, verdict, left_out);
        }
    }
    let asked: Vec<String> = asks.iter().map(|(_, target, _)| target.clone()).collect();
    let ignored: std::collections::HashSet<String> =
        tracked::ignores(&top, &asked).into_iter().collect();
    for (index, target, at) in asks {
        let page = &pages[index];
        let verdict = links::path_finish(&tree, &page.path, &target, ignored.contains(&target));
        record(
            &mut findings,
            &mut unjudged,
            page,
            at,
            (verdict, None),
            set_aside(&page.path),
        );
    }
    findings.sort_by(|a, b| (&a.path, a.line, a.column).cmp(&(&b.path, b.line, b.column)));
    unjudged.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    counts.not_judged = unjudged.len();

    let mut ids: HashMap<&str, Vec<&str>> = HashMap::new();
    for page in &pages {
        if let Some(id) = &page.said.id {
            ids.entry(id).or_default().push(&page.path);
        }
    }
    let readable: Vec<records::Page> = pages
        .iter()
        .filter(|page| !set_aside(&page.path))
        .map(|page| records::Page {
            path: &page.path,
            source: page.source.as_deref(),
            said: &page.said,
        })
        .collect();
    let records = records::read(&readable, &ids, &|path| read(&top, path).ok());
    let uses_headwater = top.join(".headwater").is_dir() || root.join(".headwater").is_dir();

    let report = Report {
        root: &shown_root,
        pages: pages.len(),
        counts,
        findings,
        unjudged,
        records,
        excluded,
        not_read,
        uses_headwater,
    };
    Printed {
        out: match args.json {
            true => report.json(root),
            false => report.text(args.all),
        },
        err: String::new(),
        ok: true,
    }
}

/// The tracked path a link leads to, where the link stands.
fn stands_on(tree: &Tree, top: &Path, page: &str, link: &headwater_doc::Link) -> Option<String> {
    if address::leaves(&link.destination, link.form) {
        return None;
    }
    let (path, _) = address::split_fragment(&link.destination);
    match links::path_step(tree, top, page, path, &link.destination) {
        Step::Done(Verdict::Fine(at)) => at,
        _ => None,
    }
}

/// The heading verdict for `fragment` on the page at `target`, and the page it
/// was judged against. A fine link where `target` is no Markdown file that was
/// read.
fn judge_heading(
    anchors: &HashMap<String, Anchors>,
    tree: &Tree,
    target: &str,
    fragment: Option<&str>,
) -> (Verdict, Option<String>) {
    let Some(fragment) = fragment else {
        return (Verdict::Fine(None), None);
    };
    let page = match tree.is_dir(target) {
        true => ["README.md", "readme.md", "README.mdx", "index.md"]
            .iter()
            .map(|name| match target.is_empty() {
                true => name.to_string(),
                false => format!("{target}/{name}"),
            })
            .find(|path| anchors.contains_key(path)),
        false => Some(target.to_string()),
    };
    match page
        .as_deref()
        .and_then(|page| anchors.get(page).map(|a| (page, a)))
    {
        Some((page, anchors)) => (anchors.judge(fragment), Some(page.to_string())),
        None => (Verdict::Fine(None), None),
    }
}

fn record(
    findings: &mut Vec<Finding>,
    unjudged: &mut Vec<Unjudged>,
    page: &Page,
    at: usize,
    (verdict, heading): (Verdict, Option<String>),
    left_out: bool,
) {
    let link = &page.links[at];
    match verdict {
        Verdict::Fine(_) => {}
        Verdict::NotJudged(reason) => unjudged.push(Unjudged {
            path: page.path.clone(),
            line: link.span.start.line,
            destination: link.destination.clone(),
            reason,
        }),
        Verdict::Broken(problem, repair) => {
            let heading = heading.map(|page_path| {
                let fragment = address::split_fragment(&link.destination).1;
                (fragment.unwrap_or_default(), page_path)
            });
            findings.push(Finding {
                path: page.path.clone(),
                line: link.span.start.line,
                column: link.span.start.col,
                destination: link.destination.clone(),
                problem,
                repair,
                heading,
                left_out,
            });
        }
    }
}

/// Read a tracked page: a regular file, reached through no symbolic link,
/// under the size limit, and UTF-8.
fn read(top: &Path, path: &str) -> Result<String, &'static str> {
    let full = top.join(path);
    let meta = full.symlink_metadata().map_err(|_| "it is not on disk")?;
    if !meta.is_file() {
        return Err("it is not a regular file on disk");
    }
    let inside = match (full.parent().map(Path::canonicalize), top.canonicalize()) {
        (Some(Ok(dir)), Ok(top)) => dir.starts_with(top),
        _ => false,
    };
    if !inside {
        return Err("a symbolic link leads to it from outside the repository");
    }
    if meta.len() > LARGEST {
        return Err("it is larger than 8 MB");
    }
    let bytes = std::fs::read(&full).map_err(|_| "it could not be read")?;
    String::from_utf8(bytes).map_err(|_| "it is not UTF-8 text")
}

#[derive(Default)]
struct Counts {
    inside: usize,
    images: usize,
    web: usize,
    not_judged: usize,
}

struct Report<'a> {
    root: &'a str,
    pages: usize,
    counts: Counts,
    findings: Vec<Finding>,
    unjudged: Vec<Unjudged>,
    records: records::Records,
    excluded: Vec<String>,
    not_read: Vec<(String, &'static str)>,
    uses_headwater: bool,
}

/// How many findings the default text prints.
const SHOWN: usize = 10;

impl Report<'_> {
    fn text(&self, all: bool) -> String {
        let mut out = String::new();
        let main: Vec<&Finding> = self.findings.iter().filter(|f| !f.left_out).collect();
        let aside: Vec<&Finding> = self.findings.iter().filter(|f| f.left_out).collect();
        let dead = main
            .iter()
            .filter(|f| f.problem == Problem::DeadHeading)
            .count();
        let broken = main.len() - dead;
        let mut headline = Vec::new();
        if broken > 0 {
            headline.push(counted(broken, "broken link", "broken links"));
        }
        if dead > 0 {
            headline.push(counted(dead, "dead heading link", "dead heading links"));
        }
        if self.pages == 0 {
            out.push_str("No Markdown files to read.\n\n");
            out.push_str(
                "This command reads the .md, .mdx and .markdown files that git tracks. If yours \
                 are new, run git add and try again.\n",
            );
            self.not_read_lines(&mut out);
            out.push_str("\nNothing was written to this repository.\n");
            return out;
        }
        if self.counts.inside == 0 {
            out.push_str("No links inside this repository to check.\n\n");
            let _ = writeln!(
                out,
                "Read {}.",
                counted(self.pages, "Markdown file", "Markdown files")
            );
        } else {
            match headline.is_empty() {
                true => out.push_str("No broken links.\n\n"),
                false => {
                    let _ = writeln!(out, "{}.\n", headline.join(", "));
                }
            }
            let limit = if all { usize::MAX } else { SHOWN };
            for finding in main.iter().take(limit) {
                finding.text(&mut out);
            }
            if main.len() > limit {
                let more = main.len() - limit;
                let them = if more == 1 { "it" } else { "them" };
                let _ = writeln!(out, "{} more. See {them} with --all.\n", grouped(more));
            }
            if all && !aside.is_empty() {
                out.push_str("In templates and test files:\n\n");
                for finding in &aside {
                    finding.text(&mut out);
                }
            }
            if all && !self.unjudged.is_empty() {
                out.push_str("Not judged:\n");
                for link in &self.unjudged {
                    let _ = writeln!(
                        out,
                        "  {}:{} {}: {}",
                        visible(&link.path),
                        link.line,
                        visible(&link.destination),
                        link.reason.sentence()
                    );
                }
                out.push('\n');
            }
            let _ = write!(
                out,
                "Read {} and {} inside this repository.",
                counted(self.pages, "Markdown file", "Markdown files"),
                counted(self.counts.inside, "link", "links")
            );
            if self.findings.is_empty() && self.unjudged.is_empty() {
                out.push_str(
                    " Each link to a file finds it, and each link to a heading finds the heading.",
                );
            }
            out.push('\n');
        }
        if !self.excluded.is_empty() {
            let _ = writeln!(
                out,
                "Excluded {} by --exclude.",
                counted(self.excluded.len(), "file", "files")
            );
        }
        if !all {
            let left = match (aside.len(), self.unjudged.len()) {
                (0, 0) => None,
                (n, 0) => Some(format!(
                    "{} in templates and test files",
                    counted(n, "broken link", "broken links")
                )),
                (0, m) => Some(format!(
                    "{} this command cannot judge",
                    counted(m, "link", "links")
                )),
                (n, m) => Some(format!(
                    "{} in templates and test files, and {} this command cannot judge",
                    counted(n, "broken link", "broken links"),
                    counted(m, "link", "links")
                )),
            };
            if let Some(left) = left {
                let them = match aside.len() + self.unjudged.len() {
                    1 => "it",
                    _ => "them",
                };
                let _ = writeln!(out, "Left out {left}. See {them} with --all.");
            }
        }
        self.not_read_lines(&mut out);
        out.push('\n');
        let records = &self.records;
        let replaced = records.replaced_records();
        let pairs = |both: bool, way: Way| -> Vec<&OneSided> {
            records
                .one_sided
                .iter()
                .filter(|pair| pair.records == both && pair.said_by == way)
                .collect()
        };
        let unmentioned = pairs(true, Way::ReplacedBy);
        let limit = if all { usize::MAX } else { SHOWN };
        if records.seen > 0 {
            let _ = write!(
                out,
                "{} like decision records.",
                match records.seen {
                    1 => "1 file looks".to_string(),
                    n => format!("{} files look", grouped(n)),
                }
            );
            match (replaced, unmentioned.len()) {
                (0, _) => {}
                (1, 0) => {
                    out.push_str(
                        " 1 says another record replaced it, and that record mentions it.",
                    );
                }
                (1, _) => out.push_str(" 1 says another record replaced it."),
                (n, 0) => {
                    let _ = write!(
                        out,
                        " {} say another record replaced them, and each replacement mentions the \
                         record it replaced.",
                        grouped(n)
                    );
                }
                (n, _) => {
                    let _ = write!(out, " {} say another record replaced them.", grouped(n));
                }
            }
            out.push('\n');
            replacement_lines(&mut out, &unmentioned, usize::MAX);
            replacement_lines(&mut out, &pairs(true, Way::Replaces), limit);
        }
        let others: Vec<&OneSided> = records.one_sided.iter().filter(|p| !p.records).collect();
        if !others.is_empty() {
            out.push_str(match records.seen {
                0 => "Replacements that only one of the two files records:\n",
                _ => "Other replacements that only one of the two files records:\n",
            });
            replacement_lines(&mut out, &others, limit);
        }
        match (self.uses_headwater, records.seen > 0) {
            (true, _) => out.push_str(
                "This repository already uses Headwater. For its full report, run: headwater \
                 check\n",
            ),
            (false, true) => out.push_str(
                "Headwater can check this each time you commit. Each record needs a short header \
                 first.\nTo start: headwater init\n",
            ),
            (false, false) => out.push_str(
                "Headwater can also check how your documents refer to each other, each time you \
                 commit. Each document needs a short header first.\nTo start: headwater init\n",
            ),
        }
        out.push_str("\nNothing was written to this repository.\n");
        out
    }

    fn not_read_lines(&self, out: &mut String) {
        if self.not_read.is_empty() {
            return;
        }
        let _ = writeln!(
            out,
            "Not read: {}.",
            counted(self.not_read.len(), "file", "files")
        );
        for (path, why) in &self.not_read {
            let _ = writeln!(out, "  {}: {why}", visible(path));
        }
    }

    fn json(&self, root: &Path) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"survey\":1,\"root\":{},\"files\":{{\"read\":{},\"not_read\":[",
            string(&root.display().to_string()),
            self.pages
        );
        let list = |items: Vec<String>| items.join(",");
        out.push_str(&list(
            self.not_read
                .iter()
                .map(|(path, why)| {
                    format!("{{\"path\":{},\"reason\":{}}}", string(path), string(why))
                })
                .collect(),
        ));
        let _ = write!(
            out,
            "]}},\"links\":{{\"inside\":{},\"images\":{},\"web\":{},\"not_judged\":{}}},\"findings\":[",
            self.counts.inside, self.counts.images, self.counts.web, self.counts.not_judged
        );
        out.push_str(&list(
            self.findings
                .iter()
                .map(|f| {
                    format!(
                        "{{\"rule\":{},\"path\":{},\"line\":{},\"column\":{},\"destination\":{},\
                         \"problem\":{},\"repair\":{},\"left_out\":{}}}",
                        string(f.problem.rule()),
                        string(&f.path),
                        f.line,
                        f.column,
                        string(&f.destination),
                        string(f.problem.name()),
                        f.repair
                            .as_ref()
                            .map_or("null".to_string(), |r| string(r.value())),
                        f.left_out
                    )
                })
                .collect(),
        ));
        out.push_str("],\"not_judged\":[");
        out.push_str(&list(
            self.unjudged
                .iter()
                .map(|u| {
                    format!(
                        "{{\"path\":{},\"line\":{},\"destination\":{},\"reason\":{}}}",
                        string(&u.path),
                        u.line,
                        string(&u.destination),
                        string(u.reason.name())
                    )
                })
                .collect(),
        ));
        let _ = write!(
            out,
            "],\"records\":{{\"seen\":{},\"replaced\":{},\"unmentioned\":[",
            self.records.seen,
            self.records.replaced_records()
        );
        out.push_str(&list(
            self.records
                .one_sided
                .iter()
                .filter(|pair| pair.records && pair.said_by == Way::ReplacedBy)
                .map(|pair| {
                    format!(
                        "{{\"path\":{},\"by\":{}}}",
                        string(&pair.old),
                        string(&pair.new)
                    )
                })
                .collect(),
        ));
        out.push_str("]},\"replacements\":[");
        out.push_str(&list(
            self.records
                .one_sided
                .iter()
                .map(|pair| {
                    format!(
                        "{{\"old\":{},\"new\":{},\"said_by\":{}}}",
                        string(&pair.old),
                        string(&pair.new),
                        string(match pair.said_by {
                            Way::Replaces => "new",
                            Way::ReplacedBy => "old",
                        })
                    )
                })
                .collect(),
        ));
        out.push_str("],\"excluded\":[");
        out.push_str(&list(self.excluded.iter().map(|p| string(p)).collect()));
        let _ = writeln!(out, "],\"uses_headwater\":{}}}", self.uses_headwater);
        let _ = self.root;
        out
    }
}

impl Finding {
    fn text(&self, out: &mut String) {
        let _ = writeln!(out, "{}:{}", visible(&self.path), self.line);
        let destination = visible(&self.destination);
        let what = match (self.problem, &self.heading) {
            (Problem::DeadHeading, Some((fragment, page))) => format!(
                "links to #{} in {}, which has no such heading.",
                visible(fragment),
                visible(page)
            ),
            (Problem::BadAddress, _) => {
                format!("links to {destination}, which is not a usable address.")
            }
            (Problem::WrongCase, _) => {
                format!("links to {destination}, and no file of that spelling is there.")
            }
            _ => format!("links to {destination}, and no file is there."),
        };
        let _ = writeln!(out, "  {what}");
        match &self.repair {
            Some(Repair::Nearby { dir, destination }) if dir.is_empty() => {
                let _ = writeln!(
                    out,
                    "  A file of that name is at the top of the repository: {}",
                    visible(destination)
                );
            }
            Some(Repair::Nearby { dir, destination }) => {
                let _ = writeln!(
                    out,
                    "  A file of that name is in {}/: {}",
                    visible(dir),
                    visible(destination)
                );
            }
            Some(Repair::Spelling(spelling)) => {
                let _ = writeln!(out, "  Spell it as the file is: {}", visible(spelling));
            }
            Some(Repair::Parentheses(_)) => out.push_str("  Remove the parentheses around it.\n"),
            None => {}
        }
        out.push('\n');
    }
}

/// One line for each pair, up to `limit`, and a count of the rest. The second
/// file is named alone when it is beside the first, and by its path otherwise.
fn replacement_lines(out: &mut String, pairs: &[&OneSided], limit: usize) {
    let beside = |path: &str, other: &str| match links::parent(path) == links::parent(other) {
        true => path.rsplit('/').next().unwrap_or(path).to_string(),
        false => path.to_string(),
    };
    for OneSided {
        old, new, said_by, ..
    } in pairs.iter().take(limit)
    {
        let _ = match said_by {
            Way::ReplacedBy => writeln!(
                out,
                "  {} says it was replaced by {}, which does not mention it.",
                visible(old),
                visible(&beside(new, old))
            ),
            Way::Replaces => writeln!(
                out,
                "  {} says it replaces {}, which does not say it was replaced.",
                visible(new),
                visible(&beside(old, new))
            ),
        };
    }
    if pairs.len() > limit {
        let more = pairs.len() - limit;
        let them = if more == 1 { "it" } else { "them" };
        let _ = writeln!(out, "  {} more. See {them} with --all.", grouped(more));
    }
}

/// `1 broken link` or `2,048 broken links`.
fn counted(n: usize, one: &str, many: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{} {many}", grouped(n)),
    }
}

/// A count with a comma between each three digits.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A JSON string with its exact value.
fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_and_test_files_are_set_aside() {
        assert!(set_aside("docs/adr/template.md"));
        assert!(set_aside("docs/adr-template.md"));
        assert!(set_aside("docs/Template-ADR.md"));
        assert!(set_aside("src/__tests__/a.md"));
        assert!(set_aside("integration-tests/a.md"));
        assert!(!set_aside("docs/software-templates/a.md"));
        assert!(!set_aside("docs/templates-guide.md"));
        assert!(!set_aside("docs/contest.md"));
    }

    #[test]
    fn a_count_is_grouped_by_three() {
        assert_eq!(grouped(7), "7");
        assert_eq!(grouped(3642), "3,642");
        assert_eq!(grouped(1_000_000), "1,000,000");
        assert_eq!(counted(1, "link", "links"), "1 link");
        assert_eq!(counted(0, "link", "links"), "0 links");
    }

    #[test]
    fn a_json_string_carries_the_exact_value() {
        assert_eq!(string("a\"b\\c\n\u{1b}"), "\"a\\\"b\\\\c\\n\\u001b\"");
    }
}
