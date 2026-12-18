// SPDX-License-Identifier: Apache-2.0
//! The sites a consumer declaration lists: how a site builder reads the links
//! and the heading anchors of one directory (HW-DR-0179, #1982).
//!
//! A link is read the way the tree's builder reads it. With no `sites` key,
//! the engine reads a leading `/` from the repository root, adds no page
//! extension, and reads the GitHub anchor of each heading and each explicit id
//! beside it (HW-DR-0167). A VitePress tree reads none of those three that
//! way, so `corpus.sites` declares them, one directory at a time:
//!
//! ```yaml
//! corpus:
//!   root: docs
//!   sites:
//!     - root: docs
//!       page_extension: .md
//!       anchors: vitepress
//! ```
//!
//! **Which site governs.** The site that holds the citing document decides
//! how its paths are read, and the site that holds the target document decides
//! its anchors. A document under no site keeps the default reading for both.
//!
//! The declaration is a fact about this repository, which a hub cannot know,
//! so it is read from the consumer declaration and is not a source of the
//! lock (HW-DR-0146 gives the reason for a shelf path). Every refusal is here,
//! except one: a root that leads out of the repository through a symbolic
//! link, which [`crate::package::consumer`] refuses because it holds the
//! repository root (HW-DR-0141).

use crate::roots::segments;
use headwater_doc::address::AnchorRule;
use headwater_yaml::Mapping;

/// The key that lists the sites.
pub const SITES: &str = "corpus.sites";

/// The keys a site may write. Any other is refused, so a misspelled key is
/// never a site read in silence by the default rule.
const KEYS: [&str; 3] = ["root", "page_extension", "anchors"];

/// One declared site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    /// The site root as the declaration writes it, for a refusal that names
    /// the value the author wrote.
    pub written: String,
    /// The site root in its normal form, relative to the repository root:
    /// `./docs/` is `docs`, and `.` is the empty string.
    pub root: String,
    /// The extension the builder adds to a page link, such as `.md`, and
    /// nothing where the declaration names none.
    pub page_extension: Option<String>,
    /// How a heading under this site gets its anchor.
    pub anchors: AnchorRule,
}

impl Site {
    /// Whether `path`, a normalized repository path, lies under this site.
    pub fn holds(&self, path: &str) -> bool {
        self.root.is_empty()
            || path
                .strip_prefix(self.root.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    /// One line that states this site, for the cache key of a rule that reads
    /// links or anchors. Two sites that read a link the same way give one
    /// line.
    pub fn line(&self) -> String {
        format!(
            "site {} {} {}",
            self.root,
            self.page_extension.as_deref().unwrap_or("-"),
            self.anchors.name()
        )
    }
}

/// The site that holds `path`, and nothing where no site does. Sites never
/// nest, so at most one holds a path.
pub fn of<'a>(sites: &'a [Site], path: &str) -> Option<&'a Site> {
    sites.iter().find(|site| site.holds(path))
}

/// The digest of the declared sites, for the cache key, and nothing where
/// none is declared, so a key with no site is the key of an engine that had
/// no such declaration.
pub fn digest(sites: &[Site]) -> Option<String> {
    (!sites.is_empty()).then(|| {
        let lines: Vec<String> = sites.iter().map(Site::line).collect();
        headwater_hash::digest(lines.join("\n").as_bytes())
    })
}

/// The sites the `corpus` block of a consumer declaration lists, in the order
/// written, or the sentence that refuses them. `corpus_roots` are the roots
/// the same block names, which [`crate::roots::read`] has already accepted.
pub fn read(corpus: &Mapping, corpus_roots: &[String]) -> Result<Vec<Site>, String> {
    let Some(node) = corpus.get("sites") else {
        return Ok(Vec::new());
    };
    let Some(items) = node.value.as_seq() else {
        return Err(format!(
            "`{SITES}` is a list of sites, each a mapping with a `root`, and this value is not \
             one"
        ));
    };
    if items.is_empty() {
        return Err(format!(
            "`{SITES}` is an empty list; list at least one site, or remove the key"
        ));
    }
    let mut sites: Vec<Site> = Vec::with_capacity(items.len());
    for item in items {
        let Some(entry) = item.value.as_map() else {
            return Err(format!(
                "`{SITES}` holds a member that is not a mapping; write each site as a mapping \
                 with a `root`"
            ));
        };
        sites.push(site(entry)?);
    }
    for (at, one) in sites.iter().enumerate() {
        for other in sites.iter().skip(at + 1) {
            if one.root == other.root {
                return Err(format!(
                    "`{SITES}` names one directory twice, as `{}` and `{}`, and one directory \
                     is read by one site",
                    one.written, other.written
                ));
            }
            let (outer, inner) = match (one.holds(&other.root), other.holds(&one.root)) {
                (true, _) => (one, other),
                (_, true) => (other, one),
                _ => continue,
            };
            return Err(format!(
                "`{SITES}` names `{}` under `{}`, and two sites that nest would read one link \
                 two ways",
                inner.written, outer.written
            ));
        }
    }
    for site in &sites {
        let site_segments: Vec<&str> = segments(&site.root);
        let near = corpus_roots.iter().any(|corpus_root| {
            let root_segments = segments(corpus_root);
            site_segments.starts_with(&root_segments) || root_segments.starts_with(&site_segments)
        });
        if !near {
            return Err(format!(
                "`{SITES}` names `{}`, which neither holds nor lies under a corpus root, so no \
                 document of the corpus is read by it",
                site.written
            ));
        }
    }
    Ok(sites)
}

/// One member of `corpus.sites`.
fn site(entry: &Mapping) -> Result<Site, String> {
    for member in entry.iter() {
        let key = member.key.value.as_str();
        if !KEYS.contains(&key) {
            return Err(format!(
                "`{SITES}` holds a site with the key `{key}`, and a site writes `root`, \
                 `page_extension` and `anchors` alone"
            ));
        }
    }
    let scalar = |key: &str| -> Result<Option<String>, String> {
        match entry.get(key) {
            None => Ok(None),
            Some(node) => match node.value.as_scalar() {
                Some(scalar) => Ok(Some(scalar.text.clone())),
                None => Err(format!(
                    "`{SITES}` holds a site whose `{key}` is not one value on one line"
                )),
            },
        }
    };
    let Some(written) = scalar("root")? else {
        return Err(format!(
            "`{SITES}` holds a site with no `root`, and the root is the directory a link that \
             opens with `/` is read from"
        ));
    };
    if let Some(escape) = crate::containment::escapes(&written) {
        return Err(format!(
            "`{SITES}` names the root `{written}`, {}",
            escape.reason()
        ));
    }
    if written.contains(['*', '?', '[', '{']) {
        return Err(format!(
            "`{SITES}` names the root `{written}`, which holds a wildcard, and a site root is \
             one literal directory"
        ));
    }
    let page_extension = scalar("page_extension")?;
    if let Some(extension) = &page_extension {
        let readable = extension.strip_prefix('.').is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric())
        });
        if !readable {
            return Err(format!(
                "`{SITES}` names the page extension `{extension}`, and a page extension is `.` \
                 and letters or digits, such as `.md`"
            ));
        }
        if extension.eq_ignore_ascii_case(".html") {
            return Err(format!(
                "`{SITES}` names the page extension `{extension}`, which is the extension a \
                 builder writes and not the extension of a source page; name the source's, \
                 such as `.md`"
            ));
        }
    }
    let anchors = match scalar("anchors")? {
        None => AnchorRule::Both,
        Some(value) => AnchorRule::named(&value).ok_or_else(|| {
            format!(
                "`{SITES}` names the anchor rule `{value}`, and the rules this engine reads are \
                 `github` and `vitepress`"
            )
        })?,
    };
    Ok(Site {
        root: crate::roots::normal(&written),
        written,
        page_extension,
        anchors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus(text: &str) -> Mapping {
        let loaded = headwater_yaml::load(text).expect("the YAML loads");
        loaded
            .value
            .as_map()
            .and_then(|map| map.get("corpus"))
            .and_then(|node| node.value.as_map())
            .expect("a corpus block")
            .clone()
    }

    fn sites(block: &str, roots: &[&str]) -> Result<Vec<Site>, String> {
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_string()).collect();
        read(&corpus(&format!("corpus:\n  root: docs\n{block}")), &roots)
    }

    #[test]
    fn no_key_is_no_site_and_a_site_reads_its_three_keys() {
        assert_eq!(sites("", &["docs"]), Ok(Vec::new()));
        let read = sites(
            "  sites:\n    - root: ./docs/\n      page_extension: .md\n      anchors: vitepress\n",
            &["docs"],
        )
        .expect("the site reads");
        assert_eq!(
            read,
            [Site {
                written: "./docs/".to_string(),
                root: "docs".to_string(),
                page_extension: Some(".md".to_string()),
                anchors: AnchorRule::Vitepress,
            }]
        );
        let bare = sites("  sites:\n    - root: docs\n", &["docs"]).expect("the site reads");
        assert_eq!(bare[0].page_extension, None);
        assert_eq!(bare[0].anchors, AnchorRule::Both);
    }

    /// A site may hold a corpus root, be one, or lie under one.
    #[test]
    fn a_site_holds_is_or_lies_under_a_corpus_root() {
        for root in [".", "docs", "docs/guide"] {
            assert!(
                sites(&format!("  sites:\n    - root: {root}\n"), &["docs"]).is_ok(),
                "{root}"
            );
        }
        assert!(sites("  sites:\n    - root: site\n", &["docs"]).is_err());
        assert!(sites("  sites:\n    - root: docsx\n", &["docs"]).is_err());
    }

    #[test]
    fn which_site_holds_a_path() {
        let read = sites(
            "  sites:\n    - root: docs/a\n    - root: docs/b\n",
            &["docs"],
        )
        .expect("the sites read");
        assert_eq!(
            of(&read, "docs/a/x.md").map(|site| site.root.as_str()),
            Some("docs/a")
        );
        assert_eq!(
            of(&read, "docs/a").map(|site| site.root.as_str()),
            Some("docs/a")
        );
        assert_eq!(of(&read, "docs/ab/x.md"), None);
        assert_eq!(of(&read, "docs/x.md"), None);
        let everything = sites("  sites:\n    - root: .\n", &["docs"]).expect("the site reads");
        assert!(of(&everything, "docs/x.md").is_some());
    }

    #[test]
    fn a_digest_is_absent_with_no_site_and_moves_with_each_key() {
        assert_eq!(digest(&[]), None);
        let one = |block: &str| digest(&sites(block, &["docs"]).expect("the site reads"));
        let base = one("  sites:\n    - root: docs\n");
        assert!(base.is_some());
        assert_ne!(
            base,
            one("  sites:\n    - root: docs\n      anchors: github\n")
        );
        assert_ne!(
            base,
            one("  sites:\n    - root: docs\n      page_extension: .md\n")
        );
        assert_eq!(base, one("  sites:\n    - root: ./docs/\n"));
    }

    #[test]
    fn each_refusal_names_the_key_and_the_value() {
        for (block, named) in [
            ("  sites: docs\n", "`corpus.sites`"),
            ("  sites: []\n", "empty list"),
            ("  sites:\n    - docs\n", "not a mapping"),
            (
                "  sites:\n    - root: docs\n      page_extention: .md\n",
                "`page_extention`",
            ),
            ("  sites:\n    - page_extension: .md\n", "no `root`"),
            ("  sites:\n    - root: [docs]\n", "`root`"),
            ("  sites:\n    - root: /docs\n", "`/docs`"),
            ("  sites:\n    - root: ../docs\n", "`../docs`"),
            ("  sites:\n    - root: docs/*\n", "`docs/*`"),
            (
                "  sites:\n    - root: docs\n    - root: ./docs\n",
                "`./docs`",
            ),
            (
                "  sites:\n    - root: docs\n    - root: docs/a\n",
                "`docs/a` under `docs`",
            ),
            (
                "  sites:\n    - root: docs/a\n    - root: docs\n",
                "`docs/a` under `docs`",
            ),
            ("  sites:\n    - root: site\n", "`site`"),
            (
                "  sites:\n    - root: docs\n      page_extension: md\n",
                "`md`",
            ),
            (
                "  sites:\n    - root: docs\n      page_extension: .\n",
                "`.`",
            ),
            (
                "  sites:\n    - root: docs\n      page_extension: .m-d\n",
                "`.m-d`",
            ),
            (
                "  sites:\n    - root: docs\n      page_extension: .html\n",
                "`.html`",
            ),
            (
                "  sites:\n    - root: docs\n      page_extension: .HTML\n",
                "`.HTML`",
            ),
            (
                "  sites:\n    - root: docs\n      anchors: GitHub\n",
                "`GitHub`",
            ),
            (
                "  sites:\n    - root: docs\n      anchors: both\n",
                "`both`",
            ),
        ] {
            let why = sites(block, &["docs"]).expect_err(block);
            assert!(why.contains(named), "{block}: {why}");
        }
    }
}
