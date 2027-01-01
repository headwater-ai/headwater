// SPDX-License-Identifier: Apache-2.0
//! A team declares how its site reads links and heading anchors (#1982,
//! HW-DR-0179).
//!
//! # The defect this file exists for
//!
//! A VitePress tree writes `/guide/features` for `docs/guide/features.md`,
//! because VitePress reads a leading `/` from its source directory and adds
//! the page extension itself. It writes `#build-lib` for `## build.lib`,
//! because its slug turns a dot into a hyphen. The engine read `/` as the
//! repository root, added no extension and slugged by GitHub's rule, so every
//! such link was a finding, and the only remedy was to rewrite a working site.
//! `corpus.sites` declares the site root, the page extension and the anchor
//! rule, and a site that builds then passes with no link rewritten.
//!
//! # Why these cases drive the binary
//!
//! The declaration is read by the resolver, carried by the census, bound by
//! the graph and judged by two rules and a patch. Only a run of the binary
//! shows that all of them read it. Each case assembles a scratch corpus from
//! the vendored package with one heterogeneous shelf of `design_spec`
//! documents, each with an identifier and its claim, so that the link rules
//! are the only rules with anything to say.

use crate::common;

use std::path::PathBuf;

/// The version of headwater/standard this repository vendors, read from its
/// own consumer declaration, so the scratch corpus pins what is on disk.
fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

/// The overlay: one heterogeneous shelf at `shelf`, and an identifier scheme
/// for its one kind, so a page needs no `doc_type` restated by the shelf and
/// no rule but the link rules reports on it.
fn overlay(shelf: &str) -> String {
    format!(
        "namespace: ACME\nadd:\n  shelves.site:\n    title: Site\n    path: \"{shelf}\"\n    \
         homogeneous: false\n    discriminator: doc_type\n    kinds: [design_spec]\n  \
         identifier_schemes.design_spec_id: {{pattern: \"{{namespace}}-DESIGN-SPEC-{{slug}}\", \
         namespace: ACME, allocation: minted-once}}\n  kinds.design_spec.identifier: {{scheme: \
         design_spec_id}}\n"
    )
}

/// A page: the front matter every page shares, its own identifier, and a
/// body.
fn page(slug: &str, body: &str) -> String {
    format!(
        "---\nid: ACME-DESIGN-SPEC-{slug}\ndoc_type: design_spec\ntitle: {slug}\nstatus: \
         current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One page of the \
         site.\nprovenance:\n  warrant: asserted\n  agency: human\n  evidence_basis: \
         unevidenced\n---\n\n{body}"
    )
}

/// The VitePress tree of the decisive case: each path, its slug and its body.
/// No link is rewritten from what VitePress builds.
const SITE: [(&str, &str, &str); 6] = [
    (
        "docs/index.md",
        "home",
        "# Home\n\n[a](/guide/features) [b](/guide/features.html) [c](/guide/features.md) \
         [d](/guide/) [e](/)\n\n[f](/guide/build#build-guide) \
         [g](/config/build-options#build-lib) [h](/config/build-options#_2-0-release)\n\n\
         [i](/config/build-options#custom-id) [j](/config/build-options#custom-id-1) \
         [k](/config/build-options#same-1)\n",
    ),
    (
        "docs/guide/index.md",
        "guide",
        "# Guide\n\n[a](./features) [b](./build) [c](../config/build-options#input)\n",
    ),
    (
        "docs/guide/features.md",
        "features",
        "# Features\n\nThe page the others cite.\n",
    ),
    (
        "docs/guide/build.md",
        "build",
        "# Build guide\n\nThe page beside a directory of the same name.\n",
    ),
    (
        "docs/guide/build/more.md",
        "more",
        "# More\n\nA page inside the directory.\n",
    ),
    (
        "docs/config/build-options.md",
        "options",
        "# Build Options\n\n[a](#input) [b](#_2-0-release) [c](#custom-id-1)\n\n## build.lib\n\n\
         ## input <NonInheritBadge />\n\n## Same\n\n## Same\n\n## 2.0 Release\n\n\
         ## Renamed {#custom-id}\n\n## Custom ID\n",
    ),
];

/// The planted negatives, one per line, each exactly one finding.
const BROKEN: &str = "# Broken\n\n[n1](/guide/no-such)\n\n[n2](/docs/guide/features.md)\n\n\
    [n3](/config/build-options#buildlib)\n\n[n4](/config/build-options#Build-Lib)\n\n\
    [n5](/config/build-options#renamed-custom-id)\n";

/// The `sites` block of the decisive case.
const VITEPRESS: &str = "  sites:\n    - root: docs\n      page_extension: .md\n      \
    anchors: vitepress\n";

struct Root {
    at: PathBuf,
}

impl Root {
    /// A scratch corpus with `corpus` as the body of its `corpus:` block and
    /// one shelf at `shelf`.
    fn new(label: &str, corpus: &str, shelf: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-link-sites-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        common::copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let root = Root { at };
        root.declare(corpus);
        root.write(".headwater/overlay.yml", &overlay(shelf));
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        root
    }

    /// The decisive corpus: the VitePress tree under `docs/`, read under
    /// `sites`.
    fn site(label: &str, sites: &str) -> Root {
        let root = Root::new(label, &format!("  root: docs\n{sites}"), "docs/**");
        for (path, slug, body) in SITE {
            root.page(path, slug, body);
        }
        root
    }

    /// Write the consumer declaration with `corpus` as its `corpus:` block.
    fn declare(&self, corpus: &str) {
        self.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: \
                 [design-spec, evidence-and-obligation]\n  overlay: .headwater/overlay.yml\n\
                 corpus:\n{corpus}",
                vendored_version()
            ),
        );
    }

    /// One page at `path` and the claim of its identifier.
    fn page(&self, path: &str, slug: &str, body: &str) {
        self.write(path, &page(slug, body));
        self.write(
            &format!(".headwater/ids/design_spec_id/ACME-DESIGN-SPEC-{slug}"),
            &format!("{path}\n"),
        );
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
            .args(arguments)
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
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Each reported finding as `<rule> <path>:<line>:<column>`, sorted, from
    /// the findings section alone. `Finding::render` writes the location one
    /// line above the rule.
    fn findings(&self) -> Vec<String> {
        let reported = self
            .out
            .split("\nnot reported\n")
            .next()
            .expect("split yields one part");
        let lines: Vec<&str> = reported.lines().collect();
        let mut out: Vec<String> = lines
            .windows(2)
            .filter(|pair| pair[0].contains(" ✗ ") || pair[0].contains(" ▲ "))
            // The tally above the findings, such as `19 ✗ error`, is not one.
            .filter(|pair| {
                !pair[0]
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit())
            })
            .map(|pair| {
                let rule = pair[1]
                    .split_whitespace()
                    .next()
                    .expect("a rule")
                    .to_string();
                let at = pair[0]
                    .split_whitespace()
                    .next()
                    .expect("a location")
                    .to_string();
                format!("{rule} {at}")
            })
            .collect();
        out.sort();
        out
    }

    /// The `compared` count of `rule` in a JSON report: the first `compared`
    /// after the first entry of `rules` that names it, which is the `rules`
    /// list because it comes before `findings`.
    fn compared(&self, rule: &str) -> Option<u64> {
        let entry = self.out.split(&format!("\"rule\": \"{rule}\"")).nth(1)?;
        let entry = entry.split('}').next()?;
        let value = entry.split("\"compared\": ").nth(1)?;
        value
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .ok()
    }
}

fn strings(items: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = items.iter().map(|item| (*item).to_string()).collect();
    out.sort();
    out
}

/// The decisive case. A VitePress tree under a declared site passes `check
/// --strict` with no link rewritten: a leading `/` is the site root, the page
/// extension is implied, a `.html` page and a directory index are read as the
/// builder reads them, and every heading answers to VitePress's anchor. Then
/// each planted negative is exactly one finding, and `compared` counts the
/// fragments read under the site.
///
/// Before #1982 the tree had 17 link findings and no negative was one of
/// them in the form the site gives.
#[test]
fn a_vitepress_tree_passes_under_its_declared_site_with_no_link_rewritten() {
    let root = Root::site("decisive", VITEPRESS);
    let clean = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        clean.findings(),
        Vec::<String>::new(),
        "no link of a tree the site builds is a finding\n{clean:?}"
    );
    assert_eq!(clean.code, Some(0), "the strict run passes\n{clean:?}");

    root.page("docs/guide/broken.md", "broken", BROKEN);
    let broken = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        broken.findings(),
        strings(&[
            "link.path.unresolved docs/guide/broken.md:17:1",
            "link.path.unresolved docs/guide/broken.md:19:1",
            "link.fragment.unresolved docs/guide/broken.md:21:1",
            "link.fragment.unresolved docs/guide/broken.md:23:1",
            "link.fragment.unresolved docs/guide/broken.md:25:1",
        ]),
        "each planted negative is one finding, and nothing else is\n{broken:?}"
    );
    assert!(
        broken
            .out
            .contains("nothing stands at `/docs/guide/features.md`"),
        "a miss names the destination as written\n{broken:?}"
    );

    let json = root.run(&["check", "--no-cache", "--format", "json"]);
    // index.md 6, guide/index.md 1, build-options.md 3, broken.md 3.
    assert_eq!(
        json.compared("link.fragment.unresolved"),
        Some(13),
        "every fragment read under the site is counted\n{}",
        json.out
    );
}

/// Each key is needed: with one of them gone, the tree of the decisive case
/// has findings again.
#[test]
fn removing_any_one_key_of_the_site_turns_the_decisive_tree_red() {
    for (label, sites, expected) in [
        (
            "no-extension",
            "  sites:\n    - root: docs\n      anchors: vitepress\n",
            "link.path.unresolved docs/index.md:17:1",
        ),
        (
            "no-anchors",
            "  sites:\n    - root: docs\n      page_extension: .md\n",
            "link.fragment.unresolved docs/index.md:19:31",
        ),
        ("no-sites", "", "link.path.unresolved docs/index.md:17:1"),
    ] {
        let root = Root::site(label, sites);
        let ran = root.run(&["check", "--strict", "--no-cache"]);
        assert_eq!(ran.code, Some(1), "{label}: the strict run fails\n{ran:?}");
        assert!(
            ran.findings().iter().any(|finding| finding == expected),
            "{label}: {expected} is reported\n{ran:?}"
        );
    }
}

/// The three states of `anchors` that HW-DR-0167 fixed. Absent reads the
/// GitHub anchor and the explicit id. `github` reads the GitHub anchor alone.
/// `vitepress` gives the heading its explicit id alone.
#[test]
fn the_three_anchor_states_read_an_explicit_id_as_the_decision_states() {
    let body = "# Setup page\n\n[a](#install) [b](#setup-install)\n\n## Setup {#install}\n";
    for (label, anchors, expected) in [
        ("absent", "", Vec::<&str>::new()),
        (
            "github",
            "      anchors: github\n",
            vec!["link.fragment.unresolved docs/setup.md:17:1"],
        ),
        (
            "vitepress",
            "      anchors: vitepress\n",
            vec!["link.fragment.unresolved docs/setup.md:17:15"],
        ),
    ] {
        let root = Root::new(
            label,
            &format!("  root: docs\n  sites:\n    - root: docs\n{anchors}"),
            "docs/**",
        );
        root.page("docs/setup.md", "setup", body);
        let ran = root.run(&["check", "--strict", "--no-cache"]);
        assert_eq!(
            ran.findings(),
            strings(&expected),
            "{label}: the anchors of an explicit id\n{ran:?}"
        );
    }
}

/// Each refusal of `corpus.sites` stops the run at load, and names the key
/// and the value it refuses.
#[test]
fn a_site_the_engine_cannot_read_is_refused_and_named() {
    for (label, sites, named) in [
        ("not-a-list", "  sites: docs\n", "`corpus.sites`"),
        ("empty", "  sites: []\n", "`corpus.sites`"),
        ("not-a-mapping", "  sites:\n    - docs\n", "`corpus.sites`"),
        (
            "unknown-key",
            "  sites:\n    - root: docs\n      page_extention: .md\n",
            "`page_extention`",
        ),
        ("no-root", "  sites:\n    - page_extension: .md\n", "`root`"),
        ("absolute", "  sites:\n    - root: /docs\n", "`/docs`"),
        (
            "climbs",
            "  sites:\n    - root: docs/../..\n",
            "`docs/../..`",
        ),
        ("wildcard", "  sites:\n    - root: docs/*\n", "`docs/*`"),
        (
            "twice",
            "  sites:\n    - root: docs\n    - root: ./docs/\n",
            "one directory twice",
        ),
        (
            "nested",
            "  sites:\n    - root: docs\n    - root: docs/guide\n",
            "`docs/guide`",
        ),
        ("outside", "  sites:\n    - root: site\n", "`site`"),
        (
            "extension",
            "  sites:\n    - root: docs\n      page_extension: md\n",
            "`md`",
        ),
        (
            "html",
            "  sites:\n    - root: docs\n      page_extension: .html\n",
            "`.html`",
        ),
        (
            "anchors",
            "  sites:\n    - root: docs\n      anchors: docusaurus\n",
            "`docusaurus`",
        ),
    ] {
        let root = Root::new(&format!("refused-{label}"), "  root: docs\n", "docs/**");
        root.declare(&format!("  root: docs\n{sites}"));
        root.page("docs/index.md", "home", "# Home\n");
        let ran = root.run(&["check"]);
        assert_eq!(ran.code, Some(1), "{label}: the run is refused\n{ran:?}");
        assert!(
            ran.err.contains(named),
            "{label}: the refusal names {named}\n{ran:?}"
        );
    }
}

/// A warm cache follows a change of `anchors`, which moves no binding and so
/// no `links` line of the key (#2454). Without a `sites` line in the key, the
/// second run would serve the first run's verdict.
#[test]
fn a_warm_cache_follows_a_change_of_the_anchor_rule() {
    let root = Root::site("cache", VITEPRESS);
    let first = root.run(&["check"]);
    assert_eq!(first.findings(), Vec::<String>::new(), "{first:?}");
    root.declare(
        "  root: docs\n  sites:\n    - root: docs\n      page_extension: .md\n      anchors: \
         github\n",
    );
    let warm = root.run(&["check"]);
    let cold = root.run(&["check", "--no-cache"]);
    assert_eq!(warm.out, cold.out, "the warm run is the cold run\n{warm:?}");
    assert!(
        warm.findings()
            .iter()
            .any(|finding| finding == "link.fragment.unresolved docs/index.md:19:31"),
        "under `github`, `#build-lib` names no heading\n{warm:?}"
    );
}

/// Two corpus roots, one a VitePress site and one with no site. Each document
/// reads its paths by the rule of the root it stands in, and a fragment takes
/// its anchors from the rule of the document it names.
#[test]
fn two_roots_read_each_document_by_its_own_site() {
    let root = Root::new(
        "two-roots",
        "  roots: [site, notes]\n  sites:\n    - root: site\n      page_extension: .md\n      \
         anchors: vitepress\n",
        "*/**",
    );
    root.page(
        "site/index.md",
        "home",
        "# Home\n\n[a](/config#build-lib) [b](../notes/n.md#buildlib) [c](../notes/n.md#build-lib)\n",
    );
    root.page("site/config.md", "config", "# Config\n\n## build.lib\n");
    root.page(
        "notes/n.md",
        "n",
        "# Notes\n\n[a](../site/config.md#build-lib) [b](/notes/n.md) [c](/config)\n\n## build.lib\n",
    );
    let ran = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        ran.findings(),
        strings(&[
            "link.fragment.unresolved site/index.md:17:52",
            "link.path.unresolved notes/n.md:17:51",
        ]),
        "the notes keep the default reading, and the site reads its own\n{ran:?}"
    );
}

/// The fold of 2026-12-18 (bar case 12). A folder of a site moves with its
/// claims left behind, and `check --fix` rewrites each link to it in the
/// site's own form, then a rerun is clean.
#[test]
fn check_fix_after_a_folder_move_rewrites_a_link_in_the_form_the_site_reads() {
    let root = Root::new("moved", &format!("  root: docs\n{VITEPRESS}"), "docs/**");
    root.page(
        "docs/index.md",
        "home",
        "# Home\n\n[a](/guide/features) [b](/guide/features.html#build-lib)\n",
    );
    root.page(
        "docs/guide/features.md",
        "features",
        "# Features\n\n## build.lib\n",
    );
    root.page(
        "docs/guide/sibling.md",
        "sibling",
        "# Sibling\n\n[a](./features)\n",
    );
    let before = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(before.findings(), Vec::<String>::new(), "{before:?}");

    // The page moves to `docs/handbook/`, and its claim still names the old
    // path. The sibling stays.
    std::fs::create_dir_all(root.at.join("docs/handbook")).expect("the directory is made");
    std::fs::rename(
        root.at.join("docs/guide/features.md"),
        root.at.join("docs/handbook/features.md"),
    )
    .expect("the page moves");

    let fixed = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(
        root.read("docs/index.md"),
        page(
            "home",
            "# Home\n\n[a](/handbook/features) [b](/handbook/features.html#build-lib)\n"
        ),
        "a rooted link is rewritten from the site root\n{fixed:?}"
    );
    assert_eq!(
        root.read("docs/guide/sibling.md"),
        page("sibling", "# Sibling\n\n[a](../handbook/features)\n"),
        "a relative link keeps its form\n{fixed:?}"
    );
    let after = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        after.findings(),
        Vec::<String>::new(),
        "a rerun is clean\n{after:?}"
    );
}

/// The citing page moves and its targets stay. The fix reads each destination
/// from where the page stood, through the site: `./features` is the page
/// `features.md`, and `./build` is the page `build.md` and not the directory
/// `build/` beside it, because the bind took the page first (HW-DR-0179).
#[test]
fn check_fix_after_the_citing_page_moves_reads_its_links_from_where_it_stood() {
    let root = Root::new("citer", &format!("  root: docs\n{VITEPRESS}"), "docs/**");
    root.page("docs/guide/features.md", "features", "# Features\n");
    root.page("docs/guide/build.md", "build", "# Build\n");
    root.page("docs/guide/build/more.md", "more", "# More\n");
    root.page(
        "docs/guide/reader.md",
        "reader",
        "# Reader\n\n[a](./features) [b](./build#build)\n",
    );
    let before = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(before.findings(), Vec::<String>::new(), "{before:?}");

    std::fs::create_dir_all(root.at.join("docs/handbook")).expect("the directory is made");
    std::fs::rename(
        root.at.join("docs/guide/reader.md"),
        root.at.join("docs/handbook/reader.md"),
    )
    .expect("the page moves");

    let fixed = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(
        root.read("docs/handbook/reader.md"),
        page(
            "reader",
            "# Reader\n\n[a](../guide/features) [b](../guide/build#build)\n"
        ),
        "each link is read from where the page stood, page form first\n{fixed:?}"
    );
    let after = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        after.findings(),
        Vec::<String>::new(),
        "a rerun is clean\n{after:?}"
    );
}

/// A site root that leads out of the repository through a symbolic link is
/// refused at load, as a corpus root is (HW-DR-0141).
#[cfg(unix)]
#[test]
fn a_site_root_that_leads_out_through_a_link_is_refused() {
    let root = Root::new("refused-link", "  root: docs\n", "docs/**");
    root.page("docs/index.md", "home", "# Home\n");
    let outside =
        std::env::temp_dir().join(format!("hw-link-sites-outside-{}", std::process::id()));
    std::fs::create_dir_all(&outside).expect("the outside directory is made");
    std::os::unix::fs::symlink(&outside, root.at.join("docs/out")).expect("the link is made");
    root.declare("  root: docs\n  sites:\n    - root: docs/out\n");
    let ran = root.run(&["check"]);
    let _ = std::fs::remove_dir_all(&outside);
    assert_eq!(ran.code, Some(1), "the run is refused\n{ran:?}");
    assert!(
        ran.err.contains("`docs/out`"),
        "the refusal names the root\n{ran:?}"
    );
}

/// The `sites` member of the descriptor as it is written, on one line with
/// the indentation removed. It reads from the end of `excluded` to the start
/// of `taxonomy`, so a member in another place is a failure too.
fn stated_sites(root: &Root) -> String {
    let text = root.read(".headwater/corpus.json");
    let (_, rest) = text
        .split_once("\"excluded\": [],")
        .unwrap_or_else(|| panic!("the corpus excludes nothing\n{text}"));
    let (between, _) = rest
        .split_once("\"taxonomy\": {")
        .unwrap_or_else(|| panic!("the taxonomy follows\n{text}"));
    between.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Generate, and hold that the run passed.
fn generate(root: &Root) {
    let ran = root.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "the corpus generates\n{ran:?}");
}

/// The decisive case of the descriptor (#2550). `.headwater/corpus.json`
/// states the declared site in full, and a change of the declaration alone
/// makes the file stale until the next `generate`.
#[test]
fn the_corpus_descriptor_states_each_declared_site() {
    let root = Root::site("descriptor", VITEPRESS);
    generate(&root);
    assert_eq!(
        stated_sites(&root),
        "\"sites\": [ { \"root\": \"docs\", \"page_extension\": \".md\", \"anchors\": \
         \"vitepress\" } ],"
    );
    let current = root.run(&["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");

    root.declare(&format!(
        "  root: docs\n{}",
        VITEPRESS.replace("vitepress", "github")
    ));
    let stale = root.run(&["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(
        format!("{}{}", stale.out, stale.err).contains(".headwater/corpus.json"),
        "the stale file is named\n{stale:?}"
    );

    generate(&root);
    assert_eq!(
        stated_sites(&root),
        "\"sites\": [ { \"root\": \"docs\", \"page_extension\": \".md\", \"anchors\": \
         \"github\" } ],"
    );
    let current = root.run(&["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");
}

/// A member that the declaration does not write is absent, and the name that
/// the engine gives the default anchor rule, `both`, is never written, because
/// no declaration can write it. Each root is in its normal form, and the
/// repository root is `.` and never an empty string.
#[test]
fn the_descriptor_states_a_site_as_declared_and_its_root_in_normal_form() {
    for (label, sites, expected) in [
        (
            "descriptor-bare",
            "  sites:\n    - root: ./docs/\n",
            "\"sites\": [ { \"root\": \"docs\" } ],",
        ),
        (
            "descriptor-top",
            "  sites:\n    - root: .\n      anchors: github\n",
            "\"sites\": [ { \"root\": \".\", \"anchors\": \"github\" } ],",
        ),
        (
            "descriptor-extension",
            "  sites:\n    - root: docs\n      page_extension: .md\n",
            "\"sites\": [ { \"root\": \"docs\", \"page_extension\": \".md\" } ],",
        ),
        // The extension is written in the case that the declaration gives it.
        (
            "descriptor-extension-case",
            "  sites:\n    - root: docs\n      page_extension: .MD\n",
            "\"sites\": [ { \"root\": \"docs\", \"page_extension\": \".MD\" } ],",
        ),
    ] {
        let root = Root::site(label, sites);
        generate(&root);
        assert_eq!(stated_sites(&root), expected, "{label}");
    }
}

/// Two sites are two entries in the order of the declaration, which here is
/// not the order of their names.
#[test]
fn the_descriptor_lists_two_sites_in_the_order_of_the_declaration() {
    let root = Root::new(
        "descriptor-two",
        "  roots: [docs, handbook]\n  sites:\n    - root: handbook\n      anchors: github\n    \
         - root: docs\n      anchors: vitepress\n",
        "docs/**",
    );
    root.page("docs/index.md", "home", "# Home\n");
    root.write("handbook/.gitkeep", "");
    generate(&root);
    assert_eq!(
        stated_sites(&root),
        "\"sites\": [ { \"root\": \"handbook\", \"anchors\": \"github\" }, { \"root\": \
         \"docs\", \"anchors\": \"vitepress\" } ],"
    );
}

/// With no `sites` key the member is an empty list, so a reader can tell "no
/// site is declared" from a descriptor of an engine that had no such member.
#[test]
fn the_descriptor_of_a_corpus_with_no_site_states_an_empty_list() {
    let root = Root::site("descriptor-none", "");
    generate(&root);
    assert_eq!(stated_sites(&root), "\"sites\": [],");
}

/// An ordinary edit to the text of a page under a site leaves the descriptor
/// current.
#[test]
fn an_edit_to_a_page_under_a_site_leaves_the_descriptor_current() {
    let root = Root::site("descriptor-edit", VITEPRESS);
    generate(&root);
    root.page(
        "docs/guide/features.md",
        "features",
        "# Features\n\nOther text.\n\n## A new heading\n",
    );
    let ran = root.run(&["generate", "--check"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(stated_sites(&root).contains("vitepress"));
}
