// SPDX-License-Identifier: Apache-2.0
//! `headwater survey` over git repositories with no setup: the decisive
//! fixture of #2395.
//!
//! The planted repository holds one case for each row of the case table in
//! `docs/interfaces/headwater-survey.md`, and the text and the JSON are held
//! byte for byte. Every case also holds that the run wrote nothing: each byte
//! of the tree and `git status --porcelain --ignored` are the same after it.

use crate::common;

use common::{fence, scratch_base, Ran};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A git repository with one commit, which removes itself.
struct Repo {
    at: PathBuf,
}

impl Repo {
    fn new(label: &str, files: &[(&str, &str)]) -> Repo {
        let repo = Repo::bare(label);
        for (path, text) in files {
            repo.write(path, text);
        }
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["add", "-A"]);
        repo.git(&[
            "-c",
            "user.name=survey",
            "-c",
            "user.email=survey@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "planted",
        ]);
        repo
    }

    /// A directory that is no repository.
    fn bare(label: &str) -> Repo {
        let at = scratch_base().join(format!("headwater-survey-{}-{label}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        Repo { at }
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("the directory is made");
        std::fs::write(to, text).expect("the file writes");
    }

    fn git(&self, args: &[&str]) -> String {
        let mut command = Command::new("git");
        fence(&mut command, &self.at);
        let output = command
            .arg("-C")
            .arg(&self.at)
            .args(args)
            .output()
            .expect("git runs");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn survey(&self, args: &[&str]) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        fence(&mut command, &self.at);
        let output = command
            .arg("survey")
            .args(args)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Every file under the root but `.git`, with its bytes, and what git
    /// says of the tree.
    fn state(&self) -> (BTreeMap<PathBuf, Vec<u8>>, String) {
        fn walk(dir: &Path, into: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in std::fs::read_dir(dir).expect("the directory reads") {
                let path = entry.expect("the entry reads").path();
                let meta = std::fs::symlink_metadata(&path).expect("the entry stats");
                if path.file_name().is_some_and(|name| name == ".git") {
                    continue;
                }
                if meta.is_dir() {
                    walk(&path, into);
                } else if meta.is_file() {
                    into.insert(path.clone(), std::fs::read(&path).expect("the file reads"));
                } else {
                    into.insert(path, Vec::new());
                }
            }
        }
        let mut files = BTreeMap::new();
        walk(&self.at, &mut files);
        (files, self.git(&["status", "--porcelain", "--ignored"]))
    }

    /// Run the survey and hold that it changed nothing.
    fn unchanged(&self, args: &[&str]) -> Ran {
        let before = self.state();
        let ran = self.survey(args);
        assert_eq!(
            self.state(),
            before,
            "the survey wrote to the tree: {ran:?}"
        );
        ran
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The planted repository: one link for each row of the case table.
const PLANTED: &[(&str, &str)] = &[
    (".gitignore", "dist/\n"),
    (
        "app.js",
        "// a tracked script, so `.js` is an extension the tree has\n",
    ),
    (
        "README.md",
        "# Project\n\
         \n\
         Row 1: [guide](docs/guide.md), [a directory](docs), [an escape](docs/My%20Notes.md), \
         [from the top](/docs/guide.md) and [a heading](docs/guide.md#install).\n\
         \n\
         A dead heading: [nowhere](docs/guide.md#nowhere).\n\
         \n\
         Row 2: [parentheses]((https://example.com/x)).\n\
         \n\
         Row 3: [placeholder](docs/{name}.md). Row 4: [alias](@site/docs/x.md). \
         Row 5: [site](/blog/post). Row 6: [out](../elsewhere.md).\n\
         \n\
         Row 8: [no ending](docs/guide). Row 9: [a site directory](later/) and \
         [a site page](page.html). Row 10: [a build output](build/out.pdf). \
         Row 11: [ignored](dist/bundle.js) and [untracked](notes.js).\n\
         \n\
         Row 12: [case](docs/GUIDE.md). Row 13: [gone](docs/missing.md).\n\
         \n\
         Not links to judge: ![an image](logo.png), [the web](https://example.com), \
         <a@b.c>, `[code](code.md)`, a footnote[^1].\n\
         \n\
         > [quoted](quoted.md)\n\
         \n\
         <!-- [a comment](comment.md) -->\n\
         \n\
         [^1]: footnote.md\n",
    ),
    (
        "docs/guide.md",
        "---\ntitle: Guide\n---\n\n# Guide\n\n## Install\n\nSee [the top](../CONTRIBUTING.md).\n",
    ),
    ("docs/My Notes.md", "# Notes\n"),
    ("CONTRIBUTING.md", "# Contributing\n"),
    (
        "docs/sub/page.md",
        "# Page\n\n## Also\n\n<a id=\"anchor\"></a>\n\n\
         Row 7: [a site address](guide.md). [here](#also), [an id](#anchor), \
         [case only](#ALSO), [a line](#L10), [text](#:~:text=x), [dead](#gone).\n",
    ),
    (
        "docs/sub/more.md",
        "# More\n\n## Custom {#custom .wide}\n\n## Kramdown {: #kram }\n\n<h2>Raw Title</h2>\n\n\
         Fine: [c](#custom), [k](#kram), [r](#raw-title), [u](#user-content-custom), [t](#top), \
         [readme](../../README.md#readme). Not judged: [f](#Cust_om), [i](../inc.md#anything), \
         [script page](../app.js). Broken, with a repair: [contributing](CONTRIBUTING.md).\n",
    ),
    (
        "docs/sub/forms.md",
        "# Forms\n\nEach form alone: [a query](#a=b), [a route](#/route), [a directive](#:~:note). Not one: [x](#:~x).\n",
    ),
    ("docs/app.js.md", "# App\n"),
    ("docs/inc.md", "# Inc\n\n{% include part.md %}\n"),
    (
        "docs/adr/0001-first.md",
        "# First\n\nSuperseded by [the second](0002-second.md).\n",
    ),
    (
        "docs/adr/0002-second.md",
        "# Second\n\nIt replaces an older record.\n",
    ),
    ("docs/adr/0003-third.md", "# Third\n\nSuperseded by 4.\n"),
    (
        "docs/adr/0004-fourth.md",
        "# Fourth\n\nThis replaces 0003.\n",
    ),
    (
        "docs/adr/template.md",
        "# Title\n\n[an example](yyyymmdd-xxx.md)\n",
    ),
];

#[test]
fn the_planted_repository_gives_one_verdict_per_row() {
    let repo = Repo::new("planted", PLANTED);
    // On disk and not tracked, and an ignored file on disk: row 11.
    repo.write("notes.js", "");
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(ran.err, "");
    assert_eq!(
        ran.out,
        "\
4 broken links, 3 dead heading links.

README.md:5
  links to #nowhere in docs/guide.md, which has no such heading.

README.md:7
  links to (https://example.com/x), which is not a usable address.
  Remove the parentheses around it.

README.md:13
  links to docs/GUIDE.md, and no file of that spelling is there.
  Spell it as the file is: docs/guide.md

README.md:13
  links to docs/missing.md, and no file is there.

docs/sub/forms.md:3
  links to #:~x in docs/sub/forms.md, which has no such heading.

docs/sub/more.md:9
  links to CONTRIBUTING.md, and no file is there.
  A file of that name is at the top of the repository: ../../CONTRIBUTING.md

docs/sub/page.md:7
  links to #gone in docs/sub/page.md, which has no such heading.

Read 14 Markdown files and 43 links inside this repository.
Left out 1 broken link in templates and test files, and 20 links this command cannot judge. See them with --all.

4 files look like decision records. 2 say another record replaced them.
  docs/adr/0001-first.md says it was replaced by 0002-second.md, which does not mention it.
Headwater can check this each time you commit. Each record needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
}

#[test]
fn the_json_report_carries_every_finding_and_every_link_not_judged() {
    let repo = Repo::new("json", PLANTED);
    repo.write("notes.js", "");
    let ran = repo.unchanged(&["--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // The root as JSON writes it: a backslash of a Windows path is escaped.
    let root = repo.at.display().to_string().replace('\\', "\\\\");
    let expected = format!(
        "{{\"survey\":1,\"root\":\"{root}\",\"files\":{{\"read\":14,\"not_read\":[]}},\"links\":{{\"inside\":43,\"images\":1,\"web\":2,\"not_judged\":20}},\"findings\":[{{\"rule\":\"link.fragment.unresolved\",\"path\":\"README.md\",\"line\":5,\"column\":17,\"destination\":\"docs/guide.md#nowhere\",\"problem\":\"dead_heading\",\"repair\":null,\"left_out\":false}},\
         {{\"rule\":\"link.path.unresolved\",\"path\":\"README.md\",\"line\":7,\"column\":8,\"destination\":\"(https://example.com/x)\",\"problem\":\"bad_address\",\"repair\":\"https://example.com/x\",\"left_out\":false}},\
         {{\"rule\":\"link.path.unresolved\",\"path\":\"README.md\",\"line\":13,\"column\":9,\"destination\":\"docs/GUIDE.md\",\"problem\":\"wrong_case\",\"repair\":\"docs/guide.md\",\"left_out\":false}},\
         {{\"rule\":\"link.path.unresolved\",\"path\":\"README.md\",\"line\":13,\"column\":40,\"destination\":\"docs/missing.md\",\"problem\":\"missing_file\",\"repair\":null,\"left_out\":false}},\
         {{\"rule\":\"link.path.unresolved\",\"path\":\"docs/adr/template.md\",\"line\":3,\"column\":1,\"destination\":\"yyyymmdd-xxx.md\",\"problem\":\"missing_file\",\"repair\":null,\"left_out\":true}},\
         {{\"rule\":\"link.fragment.unresolved\",\"path\":\"docs/sub/forms.md\",\"line\":3,\"column\":89,\"destination\":\"#:~x\",\"problem\":\"dead_heading\",\"repair\":null,\"left_out\":false}},\
         {{\"rule\":\"link.path.unresolved\",\"path\":\"docs/sub/more.md\",\"line\":9,\"column\":223,\"destination\":\"CONTRIBUTING.md\",\"problem\":\"missing_file\",\"repair\":\"../../CONTRIBUTING.md\",\"left_out\":false}},\
         {{\"rule\":\"link.fragment.unresolved\",\"path\":\"docs/sub/page.md\",\"line\":7,\"column\":125,\"destination\":\"#gone\",\"problem\":\"dead_heading\",\"repair\":null,\"left_out\":false}}],\"not_judged\":[{{\"path\":\"README.md\",\"line\":9,\"destination\":\"docs/{{name}}.md\",\"reason\":\"placeholder\"}},\
         {{\"path\":\"README.md\",\"line\":9,\"destination\":\"@site/docs/x.md\",\"reason\":\"alias\"}},\
         {{\"path\":\"README.md\",\"line\":9,\"destination\":\"/blog/post\",\"reason\":\"site_address\"}},\
         {{\"path\":\"README.md\",\"line\":9,\"destination\":\"../elsewhere.md\",\"reason\":\"outside\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"docs/guide\",\"reason\":\"site_page\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"later/\",\"reason\":\"site_page\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"page.html\",\"reason\":\"site_page\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"build/out.pdf\",\"reason\":\"generated\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"notes.js\",\"reason\":\"generated\"}},\
         {{\"path\":\"README.md\",\"line\":11,\"destination\":\"dist/bundle.js\",\"reason\":\"generated\"}},\
         {{\"path\":\"docs/sub/forms.md\",\"line\":3,\"destination\":\"#a=b\",\"reason\":\"heading_form\"}},\
         {{\"path\":\"docs/sub/forms.md\",\"line\":3,\"destination\":\"#/route\",\"reason\":\"heading_form\"}},\
         {{\"path\":\"docs/sub/forms.md\",\"line\":3,\"destination\":\"#:~:note\",\"reason\":\"heading_form\"}},\
         {{\"path\":\"docs/sub/more.md\",\"line\":9,\"destination\":\"#Cust_om\",\"reason\":\"other_slug\"}},\
         {{\"path\":\"docs/sub/more.md\",\"line\":9,\"destination\":\"../inc.md#anything\",\"reason\":\"included_page\"}},\
         {{\"path\":\"docs/sub/more.md\",\"line\":9,\"destination\":\"../app.js\",\"reason\":\"site_page\"}},\
         {{\"path\":\"docs/sub/page.md\",\"line\":7,\"destination\":\"guide.md\",\"reason\":\"site_address\"}},\
         {{\"path\":\"docs/sub/page.md\",\"line\":7,\"destination\":\"#ALSO\",\"reason\":\"heading_case\"}},\
         {{\"path\":\"docs/sub/page.md\",\"line\":7,\"destination\":\"#L10\",\"reason\":\"heading_form\"}},\
         {{\"path\":\"docs/sub/page.md\",\"line\":7,\"destination\":\"#:~:text=x\",\"reason\":\"heading_form\"}}],\"records\":{{\"seen\":4,\"replaced\":2,\"unmentioned\":[{{\"path\":\"docs/adr/0001-first.md\",\"by\":\"docs/adr/0002-second.md\"}}]}},\"replacements\":[{{\"old\":\"docs/adr/0001-first.md\",\"new\":\"docs/adr/0002-second.md\",\"said_by\":\"old\"}}],\"excluded\":[],\"uses_headwater\":false}}\n"
    );
    assert_eq!(ran.out, expected);
}

#[test]
fn a_repository_with_nothing_broken_says_so_and_what_it_read() {
    let repo = Repo::new(
        "clean",
        &[
            (
                "README.md",
                "# Top\n\n## Usage\n\nSee [usage](#usage) and [the guide](docs/guide.md).\n",
            ),
            ("docs/guide.md", "# Guide\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.out,
        "\
No broken links.

Read 2 Markdown files and 2 links inside this repository. Each link to a file finds it, and each link to a heading finds the heading.

Headwater can also check how your documents refer to each other, each time you commit. Each document needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
}

#[test]
fn a_repository_with_no_markdown_is_told_what_is_read() {
    let repo = Repo::new("empty", &[("main.c", "int main(void) { return 0; }\n")]);
    // A Markdown file git does not track is not read.
    repo.write("draft.md", "[gone](gone.md)\n");
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.out,
        "\
No Markdown files to read.

This command reads the .md, .mdx and .markdown files that git tracks. If yours are new, run git add and try again.

Nothing was written to this repository.
"
    );
}

#[test]
fn a_repository_with_files_and_no_links_has_none_to_check() {
    let repo = Repo::new(
        "no-links",
        &[
            ("a.md", "# A\n"),
            ("b.markdown", "# B\n"),
            ("c.mdx", "# C\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(
        ran.out,
        "\
No links inside this repository to check.

Read 3 Markdown files.

Headwater can also check how your documents refer to each other, each time you commit. Each document needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
}

#[test]
fn a_directory_that_no_repository_holds_is_refused_in_one_sentence() {
    let repo = Repo::bare("no-git");
    repo.write("README.md", "[gone](gone.md)\n");
    for args in [&[][..], &["--json"][..]] {
        let ran = repo.unchanged_outside(args);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert_eq!(ran.out, "");
        assert_eq!(
            ran.err,
            format!(
                "headwater: {} is not inside a git repository, and `headwater survey` reads the \
                 files that git tracks. Run it inside a clone\n",
                repo.at.display()
            )
        );
    }
}

impl Repo {
    /// [`Repo::unchanged`] for a directory with no `.git`, whose state is its
    /// files alone.
    fn unchanged_outside(&self, args: &[&str]) -> Ran {
        let files = |repo: &Repo| {
            let mut out = Vec::new();
            for entry in std::fs::read_dir(&repo.at).expect("the root reads") {
                let path = entry.expect("the entry reads").path();
                out.push((path.clone(), std::fs::read(&path).unwrap_or_default()));
            }
            out.sort();
            out
        };
        let before = files(self);
        let ran = self.survey(args);
        assert_eq!(files(self), before);
        ran
    }
}

#[test]
fn a_repository_that_uses_headwater_is_sent_to_check_and_its_lock_is_never_read() {
    let repo = Repo::new(
        "uses",
        &[
            ("README.md", "[gone](gone.md)\n"),
            (".headwater/taxonomy.lock", "this is not a lock\n"),
            (".headwater/overlay.yml", ": not yaml : [\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.out,
        "\
1 broken link.

README.md:1
  links to gone.md, and no file is there.

Read 1 Markdown file and 1 link inside this repository.

This repository already uses Headwater. For its full report, run: headwater check

Nothing was written to this repository.
"
    );
}

#[test]
fn an_excluded_page_is_not_read_and_still_stands_as_a_target() {
    let repo = Repo::new(
        "exclude",
        &[
            (
                "README.md",
                "[kept](generated/api.md) and [a site page](/blog/post)\n",
            ),
            ("generated/api.md", "[gone](nowhere.md)\n"),
        ],
    );
    let ran = repo.unchanged(&["--exclude", "generated/**"]);
    assert_eq!(
        ran.out,
        "\
No broken links.

Read 1 Markdown file and 2 links inside this repository.
Excluded 1 file by --exclude.
Left out 1 link this command cannot judge. See it with --all.

Headwater can also check how your documents refer to each other, each time you commit. Each document needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
}

#[test]
fn ten_findings_print_and_the_rest_are_counted() {
    let page: String = (1..=11)
        .map(|n| format!("[gone {n}](gone-{n}.md)\n\n"))
        .collect();
    let repo = Repo::new("cap", &[("README.md", &page)]);
    let ran = repo.unchanged(&[]);
    assert!(
        ran.out.starts_with("11 broken links.\n\nREADME.md:1\n"),
        "{}",
        ran.out
    );
    assert!(ran.out.contains("README.md:19\n"), "{}", ran.out);
    assert!(!ran.out.contains("README.md:21\n"), "{}", ran.out);
    assert!(
        ran.out.contains("\n1 more. See it with --all.\n"),
        "{}",
        ran.out
    );
    let all = repo.unchanged(&["--all"]);
    assert!(all.out.contains("README.md:21\n"), "{}", all.out);
    assert!(!all.out.contains("more. See"), "{}", all.out);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_out_of_the_tree_is_never_opened_or_followed() {
    let repo = Repo::bare("symlink");
    repo.write(
        "README.md",
        "[linked](linked.md) and [through](outside/x.md)\n",
    );
    let elsewhere = Repo::bare("symlink-target");
    elsewhere.write("linked.md", "[gone](gone.md)\n");
    elsewhere.write("x.md", "# X\n");
    std::os::unix::fs::symlink(elsewhere.at.join("linked.md"), repo.at.join("linked.md")).unwrap();
    std::os::unix::fs::symlink(&elsewhere.at, repo.at.join("outside")).unwrap();
    repo.git(&["init", "-q", "-b", "main"]);
    repo.git(&["add", "-A"]);
    // A tracked page under a directory that the work tree has since made a
    // symbolic link out of the repository is not opened.
    repo.write("moved/page.md", "[gone](gone.md)\n");
    repo.git(&["add", "-A"]);
    std::fs::remove_dir_all(repo.at.join("moved")).unwrap();
    std::os::unix::fs::symlink(&elsewhere.at, repo.at.join("moved")).unwrap();
    elsewhere.write("page.md", "[gone](gone.md)\n");
    let ran = repo.unchanged(&["--json"]);
    assert!(
        ran.out.contains(
            "\"files\":{\"read\":1,\"not_read\":[{\"path\":\"moved/page.md\",\"reason\":\
             \"a symbolic link leads to it from outside the repository\"}]}"
        ),
        "{}",
        ran.out
    );
    assert!(ran.out.contains("\"findings\":[]"), "{}", ran.out);
    assert!(
        ran.out.contains(
            "\"not_judged\":[{\"path\":\"README.md\",\"line\":1,\"destination\":\"linked.md\",\"reason\":\"outside\"},\
             {\"path\":\"README.md\",\"line\":1,\"destination\":\"outside/x.md\",\"reason\":\"outside\"}]"
        ),
        "{}",
        ran.out
    );
}

#[cfg(unix)]
#[test]
fn an_escape_in_a_file_name_or_a_destination_is_printed_as_text() {
    // A destination holds a control character only between angle brackets.
    let repo = Repo::new(
        "escape",
        &[("bad\u{1b}[31mname.md", "[gone](<gone\u{1b}[0m.md>)\n")],
    );
    let ran = repo.unchanged(&[]);
    assert!(!ran.out.contains('\u{1b}'), "{:?}", ran.out);
    assert!(ran.out.contains("bad\\x1b[31mname.md:1\n"), "{:?}", ran.out);
    assert!(
        ran.out.contains("links to gone\\x1b[0m.md, and no file"),
        "{:?}",
        ran.out
    );
    // JSON carries the exact value, in JSON's own escape.
    let json = repo.unchanged(&["--json"]);
    assert!(
        json.out.contains("\"path\":\"bad\\u001b[31mname.md\""),
        "{}",
        json.out
    );
}

/// A character that reorders the line is escaped in the text and in the JSON,
/// and a parser gets back the exact value (#2442). So are DEL and C1 in the
/// JSON, as in every other JSON of the engine.
#[cfg(unix)]
#[test]
fn survey_escapes_a_character_that_reorders_the_line() {
    let repo = Repo::new(
        "reorders",
        &[("a\u{202e}dm.md", "[gone](<b\u{2066}\u{9b}\u{7f}.md>)\n")],
    );
    let text = repo.unchanged(&[]);
    assert!(text.out.contains("a\\u{202e}dm.md:1\n"), "{:?}", text.out);
    let json = repo.unchanged(&["--json"]);
    for ran in [&text, &json] {
        assert!(
            !ran.out
                .contains(['\u{202e}', '\u{2066}', '\u{9b}', '\u{7f}']),
            "{:?}",
            ran.out
        );
    }
    let read = |key: &str| {
        let steps = ["findings", "0", key].map(str::to_string);
        headwater_yaml::json::field(&json.out, &steps)
    };
    assert_eq!(read("path").as_deref(), Some("a\u{202e}dm.md"), "{json:?}");
    assert_eq!(
        read("destination").as_deref(),
        Some("b\u{2066}\u{9b}\u{7f}.md"),
        "{json:?}"
    );
}

/// Survey and `check` read one corpus, and they differ in one direction only:
/// each link survey reports is one `check` reports at the same line under the
/// same rule, and each link `check` reports is one survey reports or one it
/// does not judge.
#[test]
fn survey_never_reports_a_link_that_check_passes() {
    let root = common::Root::shaped("survey-agrees", |at| {
        let path = at.join("docs/decisions/0001-the-warrant-a-person-set.md");
        let mut text = std::fs::read_to_string(&path).expect("the decision reads");
        text.push_str(
            "\n[gone](missing.md) and [dead](#nowhere) and [case](#CONTEXT).\n\n\
             [fine](#context) and [site](/blog/post) and [placeholder](<{name}.md>).\n",
        );
        std::fs::write(&path, text).expect("the decision writes");
    });
    // The root removes its own directory, so the repository never drops.
    let repo = std::mem::ManuallyDrop::new(Repo {
        at: root.at.clone(),
    });
    repo.git(&["init", "-q", "-b", "main"]);
    repo.git(&["add", "-A"]);
    let survey = repo.unchanged(&["--json"]);
    let check = root.run(&["check", "--json"]);
    let page = "docs/decisions/0001-the-warrant-a-person-set.md";
    // Survey's findings on the page, as (rule, line).
    let findings: Vec<(String, usize)> = survey
        .out
        .split("{\"rule\":")
        .skip(1)
        .map(|f| f.split('}').next().unwrap_or_default())
        .filter(|f| f.contains(&format!("\"path\":\"{page}\"")))
        .map(|f| {
            let rule = f.split('"').nth(1).unwrap_or_default().to_string();
            let line = f
                .split("\"line\":")
                .nth(1)
                .and_then(|l| l.split(',').next())
                .and_then(|l| l.parse().ok())
                .unwrap_or_default();
            (rule, line)
        })
        .collect();
    assert_eq!(
        findings,
        vec![
            ("link.path.unresolved".to_string(), 29),
            ("link.fragment.unresolved".to_string(), 29),
        ],
        "{}",
        survey.out
    );
    // Check's link findings on the page, as (rule, line, column).
    let compact = check.out.replace("\": ", "\":");
    let checked: Vec<(String, usize, usize)> = compact
        .split("{\n")
        .filter(|f| f.contains("\"rule\":\"link.") && f.contains(&format!("\"path\":\"{page}\"")))
        .map(|f| {
            let field = |name: &str| {
                f.split(&format!("\"{name}\":"))
                    .nth(1)
                    .and_then(|v| v.split([',', '\n']).next())
                    .unwrap_or_default()
                    .trim_matches('"')
                    .to_string()
            };
            (
                field("rule"),
                field("line").parse().unwrap_or_default(),
                field("column").parse().unwrap_or_default(),
            )
        })
        .collect();
    for (rule, line) in &findings {
        assert!(
            checked.iter().any(|(r, l, _)| r == rule && l == line),
            "check does not report {rule} at {line}: {checked:?}"
        );
    }
    // Each link check reports is one survey reports, or one of the three
    // below that it does not judge.
    assert_eq!(
        checked,
        vec![
            ("link.path.unresolved".to_string(), 29, 1),
            ("link.fragment.unresolved".to_string(), 29, 24),
            ("link.fragment.unresolved".to_string(), 29, 45),
            ("link.path.unresolved".to_string(), 31, 22),
            ("link.path.unresolved".to_string(), 31, 45),
        ],
        "check's link findings on the page"
    );
    for not_judged in [
        "\"line\":29,\"destination\":\"#CONTEXT\",\"reason\":\"heading_case\"",
        "\"line\":31,\"destination\":\"/blog/post\",\"reason\":\"site_address\"",
        "\"line\":31,\"destination\":\"{name}.md\",\"reason\":\"placeholder\"",
    ] {
        assert!(survey.out.contains(not_judged), "{}", survey.out);
    }
}

/// A heading in a footnote is an anchor of its page, whether or not a marker
/// uses the note (#2892). `#own` is an id that the survey alone reads, and
/// `#twice-1` holds that such a heading counts among the repeated ones.
#[test]
fn a_heading_in_a_footnote_is_an_address() {
    let repo = Repo::new(
        "footnote-heading",
        &[
            (
                "a.md",
                "# A\n\n[plain](b.md#aside) [wide](b.md#own) [unused](b.md#spare) \
                 [raw](b.md#twice-1) [dead](b.md#nowhere)\n",
            ),
            (
                "b.md",
                "# B\n\nT[^1][^2].\n\n[^1]: ## Aside\n\n[^2]: ## Named {#own .wide}\n\n\
                 [^3]: ## Spare\n\n## Twice\n\n[^4]: ## Twice\n",
            ),
        ],
    );
    let ran = repo.unchanged(&["--json"]);
    assert!(ran.out.contains("\"inside\":5,"), "{}", ran.out);
    assert!(
        ran.out.contains(
            "\"findings\":[{\"rule\":\"link.fragment.unresolved\",\"path\":\"a.md\",\"line\":3,\
             \"column\":79,\"destination\":\"b.md#nowhere\",\"problem\":\"dead_heading\",\
             \"repair\":null,\"left_out\":false}],\"not_judged\":[]"
        ),
        "{}",
        ran.out
    );
}

#[test]
fn a_file_too_large_or_not_text_is_named_and_not_read() {
    let repo = Repo::bare("unread");
    repo.write("README.md", "# Top\n");
    std::fs::write(repo.at.join("latin.md"), b"caf\xe9 [gone](gone.md)\n").unwrap();
    let mut large = "[gone](gone.md)\n".to_string();
    large.push_str(&"x".repeat(8 * 1024 * 1024));
    repo.write("large.md", &large);
    repo.git(&["init", "-q", "-b", "main"]);
    repo.git(&["add", "-A"]);
    // Tracked, and then deleted from the work tree.
    repo.write("gone-from-disk.md", "# Gone\n");
    repo.git(&["add", "-A"]);
    std::fs::remove_file(repo.at.join("gone-from-disk.md")).unwrap();
    let ran = repo.unchanged(&[]);
    assert!(
        ran.out.contains(
            "Not read: 3 files.\n  gone-from-disk.md: it is not on disk\n  \
             large.md: it is larger than 8 MB\n  latin.md: it is not UTF-8 text\n"
        ),
        "{}",
        ran.out
    );
    assert!(
        ran.out
            .starts_with("No links inside this repository to check.\n"),
        "{}",
        ran.out
    );
}

/// The decisive fixture of #2778: both directions, between records and between
/// other files, over the whole of the text and the member of the JSON.
#[test]
fn a_replacement_that_only_the_new_document_records_is_reported() {
    let repo = Repo::new(
        "one-sided",
        &[
            ("docs/adr/0001-queue.md", "# Use a queue\n\nAccepted.\n"),
            (
                "docs/adr/0002-stream.md",
                "# Use a stream\n\nSupersedes [the queue](0001-queue.md).\n",
            ),
            ("docs/design/login.md", "# Login\n\nA form.\n"),
            (
                "docs/design/passkeys.md",
                "# Passkeys\n\nThis design replaces [login](login.md).\n",
            ),
            (
                "docs/design/export.md",
                "# Export\n\nReplaced by [reports](../reports/design.md).\n",
            ),
            ("docs/reports/design.md", "# Reports\n\nA page.\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.out,
        "\
No broken links.

Read 6 Markdown files and 3 links inside this repository. Each link to a file finds it, and each link to a heading finds the heading.

2 files look like decision records.
  docs/adr/0002-stream.md says it replaces 0001-queue.md, which does not say it was replaced.
Other replacements that only one of the two files records:
  docs/design/export.md says it was replaced by docs/reports/design.md, which does not mention it.
  docs/design/passkeys.md says it replaces login.md, which does not say it was replaced.
Headwater can check this each time you commit. Each record needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
    let json = repo.unchanged(&["--json"]);
    assert!(
        json.out.contains(
            "\"records\":{\"seen\":2,\"replaced\":0,\"unmentioned\":[]},\"replacements\":[\
             {\"old\":\"docs/adr/0001-queue.md\",\"new\":\"docs/adr/0002-stream.md\",\"said_by\":\"new\"},\
             {\"old\":\"docs/design/export.md\",\"new\":\"docs/reports/design.md\",\"said_by\":\"old\"},\
             {\"old\":\"docs/design/login.md\",\"new\":\"docs/design/passkeys.md\",\"said_by\":\"new\"}\
             ],\"excluded\":[]"
        ),
        "{}",
        json.out
    );
}

/// A repository with no record and no link still gets its replacements.
#[test]
fn a_replacement_in_a_field_needs_no_record_and_no_link() {
    let repo = Repo::new(
        "field-only",
        &[
            ("docs/login.md", "---\nid: X-1\n---\n# Login\n"),
            (
                "docs/passkeys.md",
                "---\nsupersedes: X-1\n---\n# Passkeys\n",
            ),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(
        ran.out,
        "\
No links inside this repository to check.

Read 2 Markdown files.

Replacements that only one of the two files records:
  docs/passkeys.md says it replaces login.md, which does not say it was replaced.
Headwater can also check how your documents refer to each other, each time you commit. Each document needs a short header first.
To start: headwater init

Nothing was written to this repository.
"
    );
}

/// The path and the text of each file of a case.
type Files<'a> = &'a [(&'a str, &'a str)];

/// The lines of the text that name a replacement.
fn replacements(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.contains(" says it replaces ") || l.contains(" says it was replaced by "))
        .map(str::trim)
        .collect()
}

/// The line for a new file that names a silent old one.
const NEW_SAYS: &str =
    "docs/passkeys.md says it replaces login.md, which does not say it was replaced.";

#[test]
fn each_wording_and_each_doubt_has_one_answer() {
    const OLD: (&str, &str) = ("docs/login.md", "# Login\n\nA form.\n");
    const OLD_SAYS: &str =
        "docs/login.md says it was replaced by passkeys.md, which does not mention it.";
    let late = format!(
        "# Passkeys\n{}Supersedes [login](login.md).\n",
        "\n".repeat(39)
    );
    let last = format!(
        "---\ntitle: P\n---\n# Passkeys\n{}Supersedes [login](login.md).\n",
        "\n".repeat(38)
    );
    // One silent old file, and what the new file says.
    let new: &[(&str, &str, bool)] = &[
        (
            "a table row",
            "# P\n\n| a | b |\n|---|---|\n| Supersedes | [L](login.md) |\n",
            true,
        ),
        (
            "a status line",
            "# P\n\n- **Status:** supersedes [L](login.md)\n",
            true,
        ),
        (
            "the subject This",
            "# P\n\nThis obsoletes [L](login.md).\n",
            true,
        ),
        (
            "the subject It",
            "# P\n\nIt also partly replaces the old document [L](login.md).\n",
            true,
        ),
        (
            "a colon",
            "# P\n\n**Replaces**: [L](/docs/login.md#top)\n",
            true,
        ),
        ("line 40 after the front matter", &last, true),
        ("line 41", &late, false),
        (
            "another noun",
            "# P\n\nThis feature replaces [L](login.md).\n",
            false,
        ),
        (
            "negation",
            "# P\n\nThis page no longer replaces [L](login.md).\n",
            false,
        ),
        (
            "another subject",
            "# P\n\nThis page explains what replaces [L](login.md).\n",
            false,
        ),
        (
            "a third document",
            "# P\n\n[B](b.md) supersedes [L](login.md)\n",
            false,
        ),
        (
            "a word before the link",
            "# P\n\nReplaces chapter 2 of [L](login.md).\n",
            false,
        ),
        (
            "a tool swap",
            "# P\n\nReplaces [L](login.md) with a script.\n",
            false,
        ),
        (
            "a part",
            "# P\n\nReplaces [L](login.md)'s first section.\n",
            false,
        ),
        (
            "a code fence",
            "# P\n\n```\nSupersedes [L](login.md)\n```\n",
            false,
        ),
        (
            "a block quote",
            "# P\n\n> Supersedes [L](login.md)\n",
            false,
        ),
        (
            "a comment",
            "# P\n\n<!--\nSupersedes [L](login.md)\n-->\n",
            false,
        ),
        (
            "a wrapped sentence",
            "# P\n\nThe new form, which\nreplaces [L](login.md), is fast.\n",
            false,
        ),
        (
            "a wrapped sentence after one space and a tab",
            "# P\n\nThe team no longer\n \tsupersedes [L](login.md).\n",
            false,
        ),
        (
            "an emphasized word that continues a sentence",
            "# P\n\nThe team no longer\n*supersedes* [L](login.md).\n",
            false,
        ),
        (
            "a tab after an emphasis mark",
            "# P\n\nThe team no longer\n**\tsupersedes** [L](login.md).\n",
            false,
        ),
        // An item starts a sentence of its own, whatever stands above it.
        (
            "a star item below text",
            "# P\n\nThis page:\n* supersedes [L](login.md)\n",
            true,
        ),
        (
            "a star item after one space",
            "# P\n\nThis page:\n * supersedes [L](login.md)\n",
            true,
        ),
        (
            "a star item with a tab after the mark",
            "# P\n\nThis page:\n*\tsupersedes [L](login.md)\n",
            true,
        ),
        (
            "a nested star item after one space and a tab",
            "# P\n\n* This page\n \t* supersedes [L](login.md)\n",
            true,
        ),
        (
            "a hyphen item after one space",
            "# P\n\nThis page:\n - supersedes [L](login.md)\n",
            true,
        ),
        (
            "a nested item",
            "# P\n\n- [B](b.md)\n  - Supersedes [L](login.md)\n",
            false,
        ),
        (
            "a section about another file",
            "# P\n\n## [B](b.md)\n\nSupersedes [L](login.md)\n",
            false,
        ),
        (
            "a lazy line of a quote",
            "# P\n\n> A note.\nSupersedes [L](login.md)\n",
            false,
        ),
        ("a heading", "# P\n\n## Replaces [L](login.md)\n", true),
        (
            "a status section",
            "# P\n\n## Status\n\nReplaces [L](login.md).\n",
            true,
        ),
        (
            "a status section in a footnote",
            "# P\n\nA key[^1].\n\n[^1]: ## Status\n\n    Replaces [L](login.md).\n",
            false,
        ),
        (
            "a line with no indent in a status section in a footnote",
            "# P\n\nA key[^1].\n\n[^1]: ## Status\n\n    A note\nReplaces [L](login.md).\n",
            true,
        ),
        (
            "a line of a footnote with no indent",
            "# P\n\nA key[^1].\n\n[^1]: A note\nReplaces [L](login.md).\n",
            true,
        ),
        // A heading in a footnote starts and ends no section of a line outside
        // the footnote (#2911).
        (
            "a section with a link that only a footnote opens",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\nSupersedes [L](login.md)\n",
            true,
        ),
        (
            "a section with a link that a footnote does not end",
            "# P\n\nA key[^1].\n\n## [B](b.md)\n\n[^1]: ## Note\n\nSupersedes [L](login.md)\n",
            false,
        ),
        (
            "a line directly below the heading of a footnote",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\nSupersedes [L](login.md)\n",
            true,
        ),
        (
            "a line between two footnotes",
            "# P\n\nA key[^1][^2].\n\n[^1]: ## [B](b.md)\n\nSupersedes [L](login.md)\n\n[^2]: A note\n",
            true,
        ),
        // A line in a footnote takes the last heading above it of any kind.
        (
            "a line of a footnote whose heading holds a link",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\n    A note\nSupersedes [L](login.md)\n",
            false,
        ),
        (
            "the same line with one space",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\n    A note\n Supersedes [L](login.md)\n",
            false,
        ),
        // The indent is four columns, so the footnote holds the line, and its
        // paragraph starts after the indent.
        (
            "a paragraph of the same footnote after one space and a tab",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\n \tSupersedes [L](login.md)\n",
            false,
        ),
        // The text of an item and of a cell starts after its mark.
        (
            "an item of the same footnote in a list with blank lines",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\n \t- Supersedes [L](login.md)\n\n \t- A note\n",
            false,
        ),
        (
            "a table row of the same footnote",
            "# P\n\nA key[^1].\n\n[^1]: ## [B](b.md)\n\n \t| a | b |\n \t|---|---|\n \t| Supersedes | [L](login.md) |\n",
            false,
        ),
        (
            "a line of a footnote whose heading of level 1 holds a link",
            "# P\n\nA key[^1].\n\n[^1]: # [B](b.md)\n    A note\nSupersedes [L](login.md)\n",
            false,
        ),
        (
            "a line of a footnote below a heading of the page that holds a link",
            "# P\n\nA key[^1].\n\n## [B](b.md)\n\n[^1]: A note\nSupersedes [L](login.md)\n",
            false,
        ),
        (
            "a line of a footnote whose own heading holds no link",
            "# P\n\nA key[^1].\n\n## [B](b.md)\n\n[^1]: ## Note\n\n    A note\nSupersedes [L](login.md)\n",
            true,
        ),
        (
            "a line of a second footnote below the heading of a first",
            "# P\n\nA key[^1][^2].\n\n[^1]: ## [B](b.md)\n\n[^2]: A note\nSupersedes [L](login.md)\n",
            false,
        ),
        // One space is an ordinary paragraph or item. Two spaces or a tab can
        // belong to something above (#2911).
        ("one space", "# P\n\n Supersedes [L](login.md)\n", true),
        (
            "one space before an item",
            "# P\n\n - Supersedes [L](login.md)\n",
            true,
        ),
        (
            "one space and then a tab",
            "# P\n\nA key.\n \tSupersedes [L](login.md)\n",
            true,
        ),
        ("two spaces", "# P\n\n  Supersedes [L](login.md)\n", false),
        (
            "three spaces",
            "# P\n\n   Supersedes [L](login.md)\n",
            false,
        ),
        (
            "a tab",
            "# P\n\nA key.\n\tSupersedes [L](login.md)\n",
            false,
        ),
        ("an image", "# P\n\nReplaces ![L](login.md)\n", false),
        ("a number outside records", "# P\n\nReplaces 0001.\n", false),
        ("a path field", "---\nreplaces: login.md\n---\n# P\n", true),
        (
            "a path field from the top",
            "---\nobsoletes: docs/login.md\n---\n# P\n",
            true,
        ),
        (
            "a field under relations",
            "---\nrelations:\n  supersedes:\n    - login.md\n---\n# P\n",
            true,
        ),
        (
            "a field with a link",
            "---\nsupersedes: \"[L](login.md)\"\n---\n# P\n",
            true,
        ),
        (
            "a field and a sentence",
            "---\nsupersedes: login.md\n---\n# P\n\nSupersedes [L](login.md).\n",
            true,
        ),
        (
            "a field under another key",
            "---\nnotes:\n  supersedes: login.md\n---\n# P\n",
            false,
        ),
        (
            "a field that names no file",
            "---\nsupersedes: X-9\n---\n# P\n",
            false,
        ),
        (
            "front matter that does not load",
            "---\nsupersedes: login.md\n : [\n---\n# P\n",
            false,
        ),
        (
            "a file that is not Markdown",
            "# P\n\nReplaces [L](login.txt).\n",
            false,
        ),
    ];
    for (label, text, says) in new {
        let repo = Repo::new(
            "new-says",
            &[OLD, ("docs/passkeys.md", text), ("docs/login.txt", "")],
        );
        let ran = repo.unchanged(&[]);
        let expected: &[&str] = if *says { &[NEW_SAYS] } else { &[] };
        assert_eq!(replacements(&ran.out), expected, "{label}: {}", ran.out);
    }
    // The old file says it was replaced, and what the new file holds.
    let silent = ("docs/passkeys.md", "# Passkeys\n\nA key.\n");
    let link = "# The form\n\nReplaced by [P](passkeys.md).\n";
    let note = "[^a]: # Note heading\n\n# The form\n\nReplaced by [P](passkeys.md).\n";
    let from_old: &[(&str, Files, bool)] = &[
        ("a link", &[("docs/login.md", link), silent], true),
        (
            "a sentence with a tail",
            &[
                (
                    "docs/login.md",
                    "# F\n\nReplaced by [P](passkeys.md) with a note.\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "a status field",
            &[
                (
                    "docs/login.md",
                    "---\nstatus: superseded by passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "a hyphen field",
            &[
                (
                    "docs/login.md",
                    "---\nobsoleted-by: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field succeeded_by",
            &[
                (
                    "docs/login.md",
                    "---\nsucceeded_by: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field succeeded-by",
            &[
                (
                    "docs/login.md",
                    "---\nsucceeded-by: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field succeededBy",
            &[
                ("docs/login.md", "---\nsucceededBy: passkeys.md\n---\n# F\n"),
                silent,
            ],
            true,
        ),
        (
            "the field succeededBy with a list",
            &[
                (
                    "docs/login.md",
                    "---\nsucceededBy:\n  - passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field succeeded_by under relations",
            &[
                (
                    "docs/login.md",
                    "---\nrelations:\n  succeeded_by: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field supersededBy",
            &[
                (
                    "docs/login.md",
                    "---\nsupersededBy: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            true,
        ),
        (
            "the field replacedBy",
            &[
                ("docs/login.md", "---\nreplacedBy: passkeys.md\n---\n# F\n"),
                silent,
            ],
            true,
        ),
        (
            "the field obsoletedBy",
            &[
                ("docs/login.md", "---\nobsoletedBy: passkeys.md\n---\n# F\n"),
                silent,
            ],
            true,
        ),
        // Both files record the pair, so there is no line (#2821).
        (
            "succeeded_by and supersedes",
            &[
                (
                    "docs/login.md",
                    "---\nsucceeded_by: passkeys.md\n---\n# F\n",
                ),
                ("docs/passkeys.md", "---\nsupersedes: login.md\n---\n# P\n"),
            ],
            false,
        ),
        (
            "succeeded-by and supersedes",
            &[
                (
                    "docs/login.md",
                    "---\nsucceeded-by: passkeys.md\n---\n# F\n",
                ),
                ("docs/passkeys.md", "---\nsupersedes: login.md\n---\n# P\n"),
            ],
            false,
        ),
        (
            "succeededBy and supersedes",
            &[
                ("docs/login.md", "---\nsucceededBy: passkeys.md\n---\n# F\n"),
                ("docs/passkeys.md", "---\nsupersedes: login.md\n---\n# P\n"),
            ],
            false,
        ),
        // The words are a field, and not a wording of prose or of `status`.
        (
            "succeeded by in prose",
            &[
                ("docs/login.md", "# F\n\nSucceeded by [P](passkeys.md).\n"),
                silent,
            ],
            false,
        ),
        (
            "succeeded by in a status field",
            &[
                (
                    "docs/login.md",
                    "---\nstatus: succeeded by passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            false,
        ),
        // A hyphen or an underscore stands only between the two words.
        (
            "a mark inside a word",
            &[
                (
                    "docs/login.md",
                    "---\nsuper_seded_by: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            false,
        ),
        (
            "a field that only starts with succeeded_by",
            &[
                (
                    "docs/login.md",
                    "---\nsucceeded_by_date: passkeys.md\n---\n# F\n",
                ),
                silent,
            ],
            false,
        ),
        (
            "a feature",
            &[
                (
                    "docs/login.md",
                    "# F\n\nThis feature is replaced by [P](passkeys.md).\n",
                ),
                silent,
            ],
            false,
        ),
        (
            "the name",
            &[
                ("docs/login.md", link),
                ("docs/passkeys.md", "# P\n\nSee [it](login.md).\n"),
            ],
            false,
        ),
        (
            "the title",
            &[
                ("docs/login.md", link),
                ("docs/passkeys.md", "# P\n\nAfter the form.\n"),
            ],
            false,
        ),
        // A heading in a footnote is no title of the page (#2911).
        (
            "the title below a footnote with a heading",
            &[
                ("docs/login.md", note),
                ("docs/passkeys.md", "# Passkeys\n\nReplaces The form.\n"),
            ],
            false,
        ),
        (
            "the title above a second heading",
            &[
                (
                    "docs/login.md",
                    "# The form\n\n## Details\n\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/passkeys.md", "# Passkeys\n\nReplaces The form.\n"),
            ],
            false,
        ),
        (
            "a title of level 2",
            &[
                (
                    "docs/login.md",
                    "## Old way\n\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/passkeys.md", "# Passkeys\n\nReplaces Old way.\n"),
            ],
            false,
        ),
        (
            "the heading of a footnote above the title",
            &[
                ("docs/login.md", note),
                ("docs/passkeys.md", "# Passkeys\n\nNote heading.\n"),
            ],
            true,
        ),
        (
            "the heading of a footnote on a page with no title",
            &[
                (
                    "docs/login.md",
                    "[^a]: # Note heading\n\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/passkeys.md", "# Passkeys\n\nNote heading.\n"),
            ],
            true,
        ),
        (
            "the title field",
            &[
                (
                    "docs/login.md",
                    "---\ntitle: Old way\n---\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/passkeys.md", "# P\n\nNot the old way.\n"),
            ],
            false,
        ),
        (
            "the id in a field",
            &[
                (
                    "docs/login.md",
                    "---\nid: X-1\n---\n# The form\n\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/passkeys.md", "---\nsupersedes: X-1\n---\n# P\n"),
            ],
            false,
        ),
        (
            "the path in a field",
            &[
                (
                    "docs/login/README.md",
                    "# The form\n\nReplaced by [P](../passkeys.md).\n",
                ),
                (
                    "docs/passkeys.md",
                    "---\nsupersedes: login/README.md\n---\n# P\n",
                ),
            ],
            false,
        ),
        (
            "a link to itself",
            &[("docs/login.md", "# F\n\nReplaced by [P](login.md).\n")],
            false,
        ),
        (
            "a file that says it replaces itself",
            &[("docs/login.md", "# F\n\nSupersedes [F](login.md).\n")],
            false,
        ),
        (
            "a template",
            &[
                (
                    "docs/templates/login.md",
                    "# F\n\nReplaced by [P](passkeys.md).\n",
                ),
                ("docs/templates/passkeys.md", "# P\n"),
            ],
            false,
        ),
        (
            "a template as the target",
            &[
                (
                    "docs/login.md",
                    "# F\n\nReplaced by [P](templates/passkeys.md).\n",
                ),
                ("docs/templates/passkeys.md", "# P\n"),
            ],
            false,
        ),
    ];
    for (label, files, says) in from_old {
        let repo = Repo::new("from-old", files);
        let ran = repo.unchanged(&[]);
        let expected: &[&str] = if *says { &[OLD_SAYS] } else { &[] };
        assert_eq!(replacements(&ran.out), expected, "{label}: {}", ran.out);
    }
}

#[test]
fn records_and_groups_of_files_are_paired_one_line_each() {
    let cases: &[(&str, Files, &[&str])] = &[
        (
            "a chain",
            &[
                ("adr/0001-a.md", "# A\n\nSuperseded by [B](0002-b.md)\n"),
                ("adr/0002-b.md", "# B\n\nSupersedes [A](0001-a.md)\n"),
                ("adr/0003-c.md", "# C\n\nSupersedes [B](0002-b.md)\n"),
            ],
            &["adr/0003-c.md says it replaces 0002-b.md, which does not say it was replaced."],
        ),
        (
            "a number",
            &[
                ("adr/0001-a.md", "# A\n"),
                ("adr/0002-b.md", "# B\n\nSupersedes ADR-0001.\n"),
                ("adr/0003-c.md", "# C\n\nReplaces 2 services.\n"),
                ("adr/0004-d.md", "# D\n\nReplaces 2,000.\n"),
                ("adr/0005-e.md", "# E\n\nReplaces RFC 2.\n"),
                ("adr/0006-f.md", "# F\n\nReplaces #2.\n"),
                (
                    "adr/0007-g.md",
                    "# G\n\n```\nReplaces 2\n```\n\n> A note.\nReplaces 2\n\n<!--\nReplaces 2\n-->\n\nA <!--\nReplaces 2\n--> line.\n",
                ),
            ],
            &["adr/0002-b.md says it replaces 0001-a.md, which does not say it was replaced."],
        ),
        (
            "a number with two holders",
            &[
                ("adr/0001-a.md", "# A\n"),
                ("adr/0001-b.md", "# B\n"),
                ("adr/0002-c.md", "# C\n\nSupersedes 0001\n"),
            ],
            &[],
        ),
        (
            "a number in a field, and the old wordings of records",
            &[
                ("adr/0001-a.md", "# A\n"),
                ("adr/0002-b.md", "---\nsupersedes: 1\n---\n# B\n"),
                ("adr/0003-c.md", "# C\n\nReplaced by HW-ADR-0004.\n"),
                ("adr/0004-d.md", "# D\n"),
            ],
            &[
                "adr/0003-c.md says it was replaced by 0004-d.md, which does not mention it.",
                "adr/0002-b.md says it replaces 0001-a.md, which does not say it was replaced.",
            ],
        ),
        (
            "two records that agree by a number with no zeros",
            &[
                ("adr/0001-a.md", "---\nsuperseded_by: 2\n---\n# A\n"),
                ("adr/0002-b.md", "---\nsupersedes: 1\n---\n# B\n"),
            ],
            &[],
        ),
        (
            "an id in the prose of the new file",
            &[
                ("login.md", "---\nid: X-1\n---\n# Login\n\nReplaced by [P](keys.md)\n"),
                ("keys.md", "# P\n\nX-1 was slow.\n"),
            ],
            &[],
        ),
        (
            "a field value with a fragment",
            &[
                ("a/old.md", "# Old\n"),
                ("a/new.md", "---\nsupersedes: old.md#x\n---\n# New\n"),
            ],
            &["a/new.md says it replaces old.md, which does not say it was replaced."],
        ),
        (
            "a field value that is a path from the file and from the top",
            &[
                ("a/x/old.md", "# Old\n"),
                ("x/old.md", "# Old\n"),
                ("a/new.md", "---\nsupersedes: x/old.md\n---\n# New\n"),
            ],
            &["a/new.md says it replaces a/x/old.md, which does not say it was replaced."],
        ),
        (
            "an active wording in the status field",
            &[
                ("a/old.md", "# Old\n"),
                ("a/new.md", "---\nstatus: supersedes old.md\n---\n# New\n"),
            ],
            &[],
        ),
        (
            "an id with two holders",
            &[
                ("a.md", "---\nid: X-1\n---\n# A\n"),
                ("b.md", "---\nid: X-1\n---\n# B\n"),
                ("c.md", "---\nsupersedes: X-1\n---\n# C\n"),
            ],
            &[],
        ),
        (
            "a list of fields and a list of links",
            &[
                ("a.md", "---\nid: X-1\n---\n# A\n"),
                ("b.md", "# B\n"),
                ("c.md", "---\nsupersedes: [X-1, b.md]\n---\n# C\n"),
                (
                    "d.md",
                    "# D\n\nReplaces [A](a.md), [B](b.md) and [C](c.md).\n",
                ),
                (
                    "e.md",
                    "# E\n\nReplaces [A](a.md) and [B](b.md) holds the rest.\n",
                ),
                ("f.md", "# F\n\nReplaces [A](a.md), beside [B](b.md)\n"),
            ],
            &[
                "c.md says it replaces a.md, which does not say it was replaced.",
                "d.md says it replaces a.md, which does not say it was replaced.",
                "e.md says it replaces a.md, which does not say it was replaced.",
                "f.md says it replaces a.md, which does not say it was replaced.",
                "c.md says it replaces b.md, which does not say it was replaced.",
                "d.md says it replaces b.md, which does not say it was replaced.",
                "d.md says it replaces c.md, which does not say it was replaced.",
            ],
        ),
        (
            "a record and another file",
            &[
                ("adr/0001-queue.md", "# Queue\n"),
                (
                    "design.md",
                    "# Stream\n\nReplaces [the ADR](adr/0001-queue.md)\n",
                ),
            ],
            &["design.md says it replaces adr/0001-queue.md, which does not say it was replaced."],
        ),
    ];
    for (label, files, expected) in cases {
        let repo = Repo::new("pairs", files);
        let ran = repo.unchanged(&[]);
        assert_eq!(&replacements(&ran.out), expected, "{label}: {}", ran.out);
    }
}

/// Many one-sided pairs do not bury the report: ten print for each group, and
/// `--all` prints the rest.
#[test]
fn ten_replacements_print_and_the_rest_are_counted() {
    let of = |count: usize| {
        let files: Vec<(String, String)> = (1..=count)
            .flat_map(|n| {
                [
                    (format!("old-{n:02}.md"), "# Old\n".to_string()),
                    (
                        format!("new-{n:02}.md"),
                        format!("# New\n\nReplaces [old](old-{n:02}.md)\n"),
                    ),
                ]
            })
            .collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
        Repo::new("replacement-cap", &files)
    };
    for (count, shown, rest) in [
        (10, 10, None),
        (11, 10, Some("\n  1 more. See it with --all.\n")),
        (13, 10, Some("\n  3 more. See them with --all.\n")),
    ] {
        let repo = of(count);
        let ran = repo.unchanged(&[]);
        assert_eq!(replacements(&ran.out).len(), shown, "{}", ran.out);
        match rest {
            Some(rest) => assert!(ran.out.contains(rest), "{}", ran.out),
            None => assert!(!ran.out.contains("more. See"), "{}", ran.out),
        }
        let all = repo.unchanged(&["--all"]);
        assert_eq!(replacements(&all.out).len(), count, "{}", all.out);
        assert!(!all.out.contains("more. See"), "{}", all.out);
    }
}

/// The lines of records that say they were replaced have no limit.
#[test]
fn every_record_that_says_a_silent_record_replaced_it_prints() {
    let files: Vec<(String, String)> = (1..=11)
        .flat_map(|n| {
            [
                (
                    format!("adr/{n:04}-old.md"),
                    format!("# Old\n\nSuperseded by [new](1{n:03}-new.md)\n"),
                ),
                (format!("adr/1{n:03}-new.md"), "# New\n".to_string()),
            ]
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
    let repo = Repo::new("record-no-cap", &files);
    let ran = repo.unchanged(&[]);
    assert_eq!(replacements(&ran.out).len(), 11, "{}", ran.out);
    assert!(!ran.out.contains("more. See"), "{}", ran.out);
}

/// The records that say they replace a silent record stop at 10 lines.
#[test]
fn ten_records_that_say_they_replace_a_silent_record_print() {
    let files: Vec<(String, String)> = (1..=11)
        .flat_map(|n| {
            [
                (format!("adr/{n:04}-old.md"), "# Old\n".to_string()),
                (
                    format!("adr/1{n:03}-new.md"),
                    format!("# New\n\nSupersedes [old]({n:04}-old.md)\n"),
                ),
            ]
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
    let repo = Repo::new("record-cap", &files);
    let ran = repo.unchanged(&[]);
    assert_eq!(replacements(&ran.out).len(), 10, "{}", ran.out);
    assert!(
        ran.out.contains("1 more. See it with --all.\n"),
        "{}",
        ran.out
    );
    let all = repo.unchanged(&["--all"]);
    assert_eq!(replacements(&all.out).len(), 11, "{}", all.out);
}

/// An old file is silent when its front matter, as raw text, and the 40 lines
/// after it hold none of `superseded`, `superceded`, `replaced`, `replacement`,
/// `obsolete`, `deprecated`, `succeeded by`, `succeeded_by`, `succeeded-by` and
/// `succeededBy`. The rule is a substring in any letter case, so each spelling
/// that three verifies found is one row here (#2778), and so is each wording
/// that they left open (#2779) and each spelling of the field (#2821).
#[test]
fn an_old_file_is_silent_only_without_the_listed_words() {
    let lines = |before: usize| format!("{}Replaced.\n", "A line.\n".repeat(before));
    let long = format!("---\n{}# superseded\n---\n# Login\n", "a: b\n".repeat(60));
    let after = format!("---\n{}---\n{}", "a: b\n".repeat(60), lines(39));
    let (last, past) = (lines(39), lines(40));
    let blank = format!("{}Replaced.\n", "\n".repeat(40));
    let rows: &[(&str, &str, bool)] = &[
        // A silent file, and the middle of a chain.
        ("a silent file", "---\nstatus: accepted\n---\n# Login\n\nA form.\n", true),
        ("the middle of a chain", "# Login\n\nSupersedes [the form](form.md).\n", true),
        ("the middle of a chain, in a field", "---\nreplaces: form.md\n---\n# Login\n", true),
        ("a link to the new file", "# Login\n\nSee also [passkeys](passkeys.md).\n", true),
        ("the active words", "# Login\n\nIt supersedes and replaces a form.\n", true),
        // Round 1: a bare status and a passive line.
        ("a bare status", "# Login\n\n## Status\n\nReplaced\n", false),
        ("a status line", "# Login\n\nStatus: Replaced\n", false),
        ("a status field", "---\nstatus: replaced\n---\n# Login\n", false),
        ("a status row", "# Login\n\n| Status | Replaced |\n|---|---|\n", false),
        ("replaced, see", "# Login\n\nReplaced, see [it](passkeys.md).\n", false),
        ("is now replaced", "# Login\n\nThis decision is now replaced.\n", false),
        ("replaced in a year by", "# Login\n\nReplaced in 2024 by [it](passkeys.md).\n", false),
        // Round 2: joined names, and a subject that ends the text before.
        ("the field supersededBy", "---\nsupersededBy: 0002\n---\n# Login\n", false),
        ("the field replacedBy", "---\nreplacedBy: 0002\n---\n# Login\n", false),
        ("the field SupersededBy", "---\nSupersededBy: 0002\n---\n# Login\n", false),
        ("the field isReplacedBy", "---\nisReplacedBy: 0002\n---\n# Login\n", false),
        ("a joined name in a line", "# Login\n\nSupersededBy: [it](passkeys.md)\n", false),
        ("a line that ends in this", "# Login\n\n## Status\n\nDo not use this.\nReplaced.\n", false),
        ("a paragraph that ends in it", "# Login\n\nNobody follows it.\n\nReplaced, see [it](passkeys.md).\n", false),
        ("a cell that ends in it", "# Login\n\n| Team | IT |\n|---|---|\n| Replaced | 2024-05-01 |\n", false),
        ("a nested field", "---\nmeta:\n  state: Replaced\n---\n# Login\n", false),
        ("a name that only holds the word", "# Login\n\nThe argument replacedName holds a name.\n", false),
        // Round 3: a map, a list of maps and a comment.
        ("a map", "---\nsuperseded_by:\n  id: ADR-2\n---\n# Login\n", false),
        ("a list of maps", "---\nsuperseded_by:\n  - adr: 2\n    title: Passkeys\n---\n# Login\n", false),
        ("a flow map", "---\nreplaced_by: {number: 2}\n---\n# Login\n", false),
        ("a map with a path", "---\nsuperseded-by:\n  path: passkeys.md\n---\n# Login\n", false),
        ("a map in a joined name", "---\nsupersededBy:\n  id: 2\n---\n# Login\n", false),
        ("a map with a date", "---\nreplaced:\n  date: 2024-01-01\n---\n# Login\n", false),
        ("a map with by", "---\nsuperseded:\n  by: 2\n---\n# Login\n", false),
        ("a comment after a value", "---\nstatus: accepted # superseded by ADR 2\n---\n# Login\n", false),
        ("a comment line", "---\n# Replaced by passkeys.md\nstatus: accepted\n---\n# Login\n", false),
        ("a list of maps with a state", "---\nhistory:\n  - state: Replaced\n---\n# Login\n", false),
        ("front matter that does not load", "---\ntitle: \"Login\nstatus: Replaced\n---\n# Login\n", false),
        ("front matter that does not end", "---\ntitle: Login\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\na: b\nstatus: Replaced\n", false),
        // The words of #2779, and near misses that are not on the list.
        ("the misspelling", "# Login\n\nSuperceded by [it](passkeys.md).\n", false),
        ("the misspelling in a field", "---\nsupercededBy: 0002\n---\n# Login\n", false),
        ("obsolete", "# Login\n\nStatus: Obsolete\n", false),
        ("obsolete in a field", "---\nstatus: obsolete\n---\n# Login\n", false),
        ("deprecated in favor of", "# Login\n\nDeprecated in favor of [it](passkeys.md).\n", false),
        ("deprecated in a field", "---\ndeprecated: true\n---\n# Login\n", false),
        ("succeeded by", "# Login\n\nSucceeded by [it](passkeys.md).\n", false),
        ("a blank succeeded_by", "---\nsucceeded_by:\n---\n# Login\n", false),
        ("a blank succeeded-by", "---\nsucceeded-by:\n---\n# Login\n", false),
        ("a succeededBy map", "---\nsucceededBy:\n  id: 2\n---\n# Login\n", false),
        ("succeeded alone", "# Login\n\nA login that succeeded is counted.\n", true),
        ("the active misspelling", "# Login\n\nIt supercedes a form.\n", true),
        // The other two words, and words that count at the cost of a claim.
        ("obsoletes", "# Login\n\nIt obsoletes a form.\n", false),
        ("obsoleted", "# Login\n\nOBSOLETED in May.\n", false),
        ("a replacement", "# Login\n\nIts Replacement is a key.\n", false),
        ("a blank field", "---\nsuperseded_by:\n---\n# Login\n", false),
        ("an active sentence", "# Login\n\nIt replaced a form.\n", false),
        // Where the reading stops.
        ("the last line of long front matter", &long, false),
        ("line 40", &last, false),
        ("line 40 after long front matter", &after, false),
        ("line 41", &past, true),
        ("line 41 after blank lines", &blank, true),
    ];
    for (label, text, reported) in rows {
        let repo = Repo::new(
            "old-silent",
            &[
                ("docs/login.md", text),
                ("docs/form.md", "# Form\n\nReplaced.\n"),
                ("docs/passkeys.md", "# P\n\nSupersedes [L](login.md).\n"),
            ],
        );
        let ran = repo.unchanged(&[]);
        let expected: &[&str] = if *reported { &[NEW_SAYS] } else { &[] };
        assert_eq!(replacements(&ran.out), expected, "{label}: {}", ran.out);
    }
}

/// A pair is of records only when both files are, and the other pairs print
/// under a line of their own.
#[test]
fn a_record_and_another_file_are_not_a_pair_of_records() {
    let repo = Repo::new(
        "mixed",
        &[
            ("adr/0001-queue.md", "# Queue\n"),
            (
                "adr/0002-stream.md",
                "# Stream\n\nReplaces [the page](../page.md)\n",
            ),
            (
                "design.md",
                "# Design\n\nReplaces [the ADR](adr/0001-queue.md)\n",
            ),
            ("page.md", "# Page\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert!(
        ran.out.contains(
            "\n2 files look like decision records.\n\
             Other replacements that only one of the two files records:\n  \
             design.md says it replaces adr/0001-queue.md, which does not say it was replaced.\n  \
             adr/0002-stream.md says it replaces page.md, which does not say it was replaced.\n"
        ),
        "{}",
        ran.out
    );
}

/// A file name whose first characters take more than one byte each stopped the
/// command with a panic before it printed anything.
#[test]
fn a_file_name_that_is_not_ascii_is_read_like_any_other() {
    let repo = Repo::new(
        "not-ascii",
        &[
            ("docs/æøå.md", "# Å\n"),
            ("docs/adr/åøæ.md", "# Æ\n\nReplaces [Å](../æøå.md)\n"),
        ],
    );
    let ran = repo.unchanged(&[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        replacements(&ran.out),
        ["docs/adr/åøæ.md says it replaces docs/æøå.md, which does not say it was replaced."]
    );
}
