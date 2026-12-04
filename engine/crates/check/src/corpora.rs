// SPDX-License-Identifier: Apache-2.0
//! The two rules over every corpus of one repository:
//! `corpus.identifier.clash` and `corpus.search.unread`.
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! rules that the engine finds every corpus in a repository, whichever corpus
//! the check runs in, and that two corpora whose identifier schemes can spell
//! one identifier are an error. No `harvests` entry has to connect the two:
//! the clash is reported on the day the second corpus is created, and not on
//! the day somebody links them.
//!
//! # Who reads the repository
//!
//! This crate reads no file outside the corpus and calls no git. The caller
//! does the search and hands the answer over as a [`Found`] on the
//! [`crate::Context`], and `headwater_api::corpora::search` is that caller.
//! A run whose context holds no [`Found`] runs neither rule, reports nothing
//! and joins nothing to its read set. That is every run of a corpus that the
//! search does not list: one in no git work tree, one that git ignores, and
//! one on the skip list of the repository.
//!
//! # The comparison
//!
//! [`CLASH`] compares this corpus with each other found corpus, scheme by
//! scheme, through [`Template::disjoint`], which is the comparison that
//! `identifier_integrity` makes inside one lock. A corpus reports the pairs it
//! is in and no other pair, and both corpora of a pair report the same
//! sentence, because the pair is written in path order.
//!
//! # Nothing is passed over in silence
//!
//! [`UNREAD`] reports what the search found and could not compare: a corpus
//! whose lock did not read, a declaration with no lock beside it, and a
//! `.headwater/corpora.yml` that did not read. In the third case nothing is
//! skipped and no exception applies.
//!
//! # The exception is the runner's
//!
//! An `allow:` entry of `.headwater/corpora.yml` hides the clash between the
//! pair of corpora it names. This module never reads one. It says which pair
//! each finding is about, in [`Read::pairs`], and
//! [`crate::suppression::apply_between`] does the filtering, as
//! [the check layer](../../../../docs/spec/check-layer.md#suppression-is-the-runners)
//! requires.
//!
//! # Uncached, and what a gate compares
//!
//! Each verdict depends on files outside this corpus, which no instance
//! reads. So the rules create no instance and enter the findings list on
//! every run. The lock of each other corpus and the repository file join the
//! read set with the digest of their bytes, under a path that
//! [`REPOSITORY`] opens, and the set of found paths joins it as [`SET`]. A
//! gate hashes each one again from the git top level, so it carries a verdict
//! across a repository in which no corpus moved and voids it when one did.

use crate::finding::{Finding, Severity};
use crate::instance::Input;
use crate::scope::Scope;
use headwater_meta::identifier::Template;
use headwater_resolve::package::CONSUMER;

pub const CLASH: &str = "corpus.identifier.clash";
pub const UNREAD: &str = "corpus.search.unread";

/// The grain of both rules: a fact about the repository this corpus is in,
/// so neither creates an instance.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`read`] reached a verdict, for both rules.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: a front-matter schema has no instance to hold these against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// The file that holds the skip list and the exceptions of a repository, as
/// a path from the git top level.
pub const FILE: &str = ".headwater/corpora.yml";

/// The read-set path of the set of corpora the search found. It is no file:
/// its digest is over the list of found paths.
pub const SET: &str = "repository.corpora";

/// What opens the read-set path of a file that is read from the git top
/// level and not from the corpus root.
pub const REPOSITORY: &str = "repository:";

/// One identifier scheme, as a lock declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheme {
    pub name: String,
    pub pattern: String,
    pub namespace: String,
}

/// What the search read of one corpus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    /// The lock read. `digest` is over the bytes of the file, and `None` for
    /// the corpus that runs the check, whose lock the read set already holds.
    Read {
        digest: Option<String>,
        schemes: Vec<Scheme>,
    },
    /// The lock did not read, and why. `digest` is over the bytes, where the
    /// file gave any.
    Unread { digest: Option<String>, why: String },
}

/// One corpus the search found and the skip list does not exclude.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Corpus {
    /// The root of the corpus as a path from the git top level, with `/`
    /// separators, and `.` for the top level itself.
    pub path: String,
    pub lock: Lock,
}

/// One entry of `allow:`, as the file writes it. Nothing is checked yet:
/// [`crate::suppression::repository`] reads the fields as it reads those of
/// a directive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allow {
    /// The line of the entry in the file.
    pub line: usize,
    pub rule: Option<String>,
    /// The corpora the entry names, as written.
    pub between: Vec<String>,
    pub until: Option<String>,
    pub reason: Option<String>,
    pub note: String,
}

/// What the search read of `.headwater/corpora.yml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum File {
    /// No file is there, which is an empty skip list and no exception.
    #[default]
    Absent,
    Read {
        /// The digest of the bytes of the file.
        digest: String,
        /// Each `skip:` entry, as a path from the git top level.
        skip: Vec<String>,
        allow: Vec<Allow>,
    },
    /// The file did not read, and why. Nothing is skipped.
    Unread { digest: Option<String>, why: String },
}

/// Every corpus of one repository, as one search found them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The corpus that runs the check, as a path from the git top level. It
    /// is one of `corpora`.
    pub here: String,
    /// Every found corpus that the skip list does not exclude, in path order.
    pub corpora: Vec<Corpus>,
    /// Every found corpus that the skip list excludes. None of them was read.
    pub skipped: Vec<String>,
    /// Every directory that holds a `.headwater/taxonomy.yml` and no lock,
    /// and that the skip list does not exclude.
    pub lockless: Vec<String>,
    pub file: File,
    /// The digest of the list of found paths, before the skip list is
    /// applied, and of whether the repository file is there.
    pub listing: String,
}

impl Found {
    /// Every found corpus but the one that runs the check.
    pub fn siblings(&self) -> impl Iterator<Item = &Corpus> {
        self.corpora
            .iter()
            .filter(move |corpus| corpus.path != self.here)
    }

    /// The `allow:` entries of the repository file, and none where the file
    /// is absent or did not read.
    pub fn allowed(&self) -> &[Allow] {
        match &self.file {
            File::Read { allow, .. } => allow,
            _ => &[],
        }
    }
}

/// Which pair of corpora one finding is about, for the runner's filter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub rule: &'static str,
    /// The message of the finding, which names both corpora and both
    /// schemes, so it identifies the finding among those of one rule.
    pub message: String,
    pub between: [String; 2],
}

/// What one run of the two rules found, and what it read.
#[derive(Debug, Default)]
pub struct Read {
    pub findings: Vec<Finding>,
    pub inputs: Vec<Input>,
    /// One for each clash finding.
    pub pairs: Vec<Pair>,
}

/// The read-set path of a file read from the git top level.
pub fn input_path(from_top: &str) -> String {
    format!("{REPOSITORY}{from_top}")
}

/// The path of a lock, given the root of its corpus from the git top level.
pub fn lock_path(corpus: &str) -> String {
    match corpus {
        "." => ".headwater/taxonomy.lock".to_string(),
        corpus => format!("{corpus}/.headwater/taxonomy.lock"),
    }
}

/// A path as an entry of the repository file may write it, in the one
/// spelling the comparison uses: no `./` in front, no `/` behind, and `.`
/// for the top level.
pub fn normal(path: &str) -> String {
    let trimmed = path.trim().trim_end_matches('/');
    let trimmed = trimmed.strip_prefix("./").unwrap_or(trimmed);
    match trimmed {
        "" => ".".to_string(),
        other => other.to_string(),
    }
}

/// Run both rules over what the search found. `None` is a corpus the search
/// does not list, and it compares nothing.
pub fn read(found: Option<&Found>) -> Read {
    let mut out = Read::default();
    let Some(found) = found else {
        return out;
    };
    out.inputs.push(Input::new(SET, Some(&found.listing)));
    match &found.file {
        File::Absent => {}
        File::Read { digest, .. } => out.inputs.push(Input::new(input_path(FILE), Some(digest))),
        File::Unread { digest, why } => {
            out.inputs
                .push(Input::new(input_path(FILE), digest.as_deref()));
            out.findings.push(unread(
                format!(
                    "`{FILE}` at the git top level did not read, so no corpus of this \
                     repository is skipped and no exception applies: {why}"
                ),
                format!(
                    "correct `{FILE}` at the git top level: it holds `skip:`, a list of paths \
                     from the top level, and `allow:`, a list of entries with `rule`, \
                     `between`, `until`, `reason` and `note`"
                ),
            ));
        }
    }
    for declaration in &found.lockless {
        out.findings.push(unread(
            format!(
                "`{}` declares a corpus of this repository that has no lock, so its \
                 identifier schemes were not compared with those of any other corpus",
                match declaration.as_str() {
                    "." => CONSUMER.to_string(),
                    at => format!("{at}/{CONSUMER}"),
                }
            ),
            format!(
                "run `headwater taxonomy resolve --root {declaration}` from the git top \
                 level, or list `{declaration}` under `skip:` in `{FILE}` there"
            ),
        ));
    }

    let mine = found
        .corpora
        .iter()
        .find(|corpus| corpus.path == found.here)
        .map(|corpus| match &corpus.lock {
            Lock::Read { schemes, .. } => templates(schemes),
            Lock::Unread { .. } => Vec::new(),
        })
        .unwrap_or_default();
    for sibling in found.siblings() {
        match &sibling.lock {
            Lock::Unread { digest, why } => {
                out.inputs.push(Input::new(
                    input_path(&lock_path(&sibling.path)),
                    digest.as_deref(),
                ));
                out.findings.push(unread(
                    format!(
                        "the lock of the corpus `{}` of this repository did not read, so its \
                         identifier schemes were not compared with those of any other corpus: \
                         {why}",
                        sibling.path
                    ),
                    format!(
                        "run `headwater taxonomy resolve --root {at}` from the git top level, \
                         or list `{at}` under `skip:` in `{FILE}` there",
                        at = sibling.path
                    ),
                ));
            }
            Lock::Read { digest, schemes } => {
                out.inputs.push(Input::new(
                    input_path(&lock_path(&sibling.path)),
                    digest.as_deref(),
                ));
                let theirs = templates(schemes);
                for (scheme, template) in &mine {
                    for (other, other_template) in &theirs {
                        if template.disjoint(other_template) {
                            continue;
                        }
                        let (finding, pair) = clash(
                            Side {
                                at: &found.here,
                                named: format!("the corpus `{}`", found.here),
                                scheme,
                            },
                            Side {
                                at: &sibling.path,
                                named: format!("the corpus `{}`", sibling.path),
                                scheme: other,
                            },
                        );
                        out.findings.push(finding);
                        out.pairs.push(pair);
                    }
                }
            }
        }
    }
    out
}

/// The clashes that have a pinned export on at least one side (#2221): each
/// pin against this corpus's own schemes, against every other pin, and
/// against every sibling a live `harvests` entry names.
///
/// `found` is what the search gave, and this comparison does not need it: a
/// tier in a repository of its own has pins and no sibling. Where it is
/// `None`, this corpus is named `.` and a pin by its path from the corpus
/// root, and no live sibling is compared, because a live entry binds nothing
/// outside a git work tree. Where it is there, each side is named by its path
/// from the git top level, which is what an `allow:` entry of the repository
/// file names in `between`.
///
/// A pin that did not read, and one that states no schemes, compares nothing
/// here. `harvest.pin.unread` and `harvest.pin.schemes_unstated` report them.
pub fn pinned(
    found: Option<&Found>,
    own: &[Scheme],
    harvests: &[crate::harvest::Harvest],
) -> (Vec<Finding>, Vec<Pair>) {
    let here = found.map_or(".", |found| found.here.as_str());
    let from_top = |at: &str| match here {
        "." => normal(at),
        here => format!("{here}/{}", normal(at)),
    };
    struct Party<'a> {
        at: String,
        named: String,
        schemes: &'a [Scheme],
        pin: bool,
    }
    let mut parties: Vec<Party<'_>> = vec![Party {
        at: here.to_string(),
        named: match found {
            Some(_) => format!("the corpus `{here}`"),
            None => "this corpus".to_string(),
        },
        schemes: own,
        pin: false,
    }];
    for harvest in harvests {
        match (&harvest.live, &harvest.schemes) {
            (None, Some(schemes)) if harvest.unread.is_none() => parties.push(Party {
                at: from_top(&harvest.at),
                named: format!(
                    "the pinned export `harvests.{}` at `{}`",
                    harvest.name, harvest.at
                ),
                schemes,
                pin: true,
            }),
            (Some(live), _) => {
                let path = normal(&live.corpus);
                let sibling = found.and_then(|found| {
                    found
                        .corpora
                        .iter()
                        .find(|corpus| corpus.path == path && corpus.path != found.here)
                });
                if let Some(Corpus {
                    lock: Lock::Read { schemes, .. },
                    ..
                }) = sibling
                {
                    parties.push(Party {
                        at: path,
                        named: format!("the corpus `{}`", normal(&live.corpus)),
                        schemes,
                        pin: false,
                    });
                }
            }
            _ => {}
        }
    }
    let mut findings = Vec::new();
    let mut pairs = Vec::new();
    for (at, one) in parties.iter().enumerate() {
        for other in &parties[at + 1..] {
            // A pair with no pin in it is the search's to compare, and
            // `read` has compared it.
            if !(one.pin || other.pin) || one.at == other.at {
                continue;
            }
            let theirs = templates(other.schemes);
            for (scheme, template) in templates(one.schemes) {
                for (other_scheme, other_template) in &theirs {
                    if template.disjoint(other_template) {
                        continue;
                    }
                    let (finding, pair) = clash(
                        Side {
                            at: &one.at,
                            named: one.named.clone(),
                            scheme,
                        },
                        Side {
                            at: &other.at,
                            named: other.named.clone(),
                            scheme: other_scheme,
                        },
                    );
                    findings.push(Finding {
                        remediation: format!(
                            "change the namespace or the pattern of one of the two schemes so \
                             that no string fits both, and export a pinned source again after \
                             its scheme changes. Where both keep the scheme for now, write an \
                             `allow:` entry in `{FILE}` at the git top level with `rule: \
                             {CLASH}`, `between: [{}, {}]`, `until` and `reason`",
                            pair.between[0], pair.between[1]
                        ),
                        ..finding
                    });
                    pairs.push(pair);
                }
            }
        }
    }
    (findings, pairs)
}

/// Every scheme whose pattern reads, with its template. A scheme whose
/// pattern does not read admits nothing, and the check of its own corpus
/// reports it.
pub fn templates(schemes: &[Scheme]) -> Vec<(&Scheme, Template)> {
    schemes
        .iter()
        .filter_map(|scheme| {
            Template::parse(&scheme.pattern, &scheme.namespace)
                .ok()
                .map(|template| (scheme, template))
        })
        .collect()
}

/// One side of a clash.
pub struct Side<'a> {
    /// What an `allow:` entry names this side by: a path from the git top
    /// level.
    pub at: &'a str,
    /// How the message names it.
    pub named: String,
    pub scheme: &'a Scheme,
}

/// The finding for one pair of schemes that can spell one identifier, and
/// the pair it is about. The two sides are written in the order of their
/// paths, so each corpus of the pair reports the same sentence.
pub fn clash(one: Side<'_>, other: Side<'_>) -> (Finding, Pair) {
    let (first, second) = match one.at <= other.at {
        true => (one, other),
        false => (other, one),
    };
    let describe = |side: &Side<'_>| {
        format!(
            "`identifier_schemes.{}.pattern` of {} is `{}` in namespace `{}`",
            side.scheme.name, side.named, side.scheme.pattern, side.scheme.namespace
        )
    };
    let message = format!(
        "{} and {} admit one string, so two records could carry one identifier. {}. {}",
        first.named,
        second.named,
        describe(&first),
        describe(&second)
    );
    let finding = Finding {
        rule: CLASH,
        severity: Severity::Error,
        obligation: None,
        path: CONSUMER.to_string(),
        line: 0,
        column: 0,
        message: message.clone(),
        remediation: format!(
            "change the namespace or the pattern of one of the two schemes so that no string \
             fits both. Where the two are never read together, list one under `skip:` in \
             `{FILE}` at the git top level. Where both keep the scheme for now, write an \
             `allow:` entry there with `rule: {CLASH}`, `between: [{}, {}]`, `until` and \
             `reason`",
            first.at, second.at
        ),
        patch: None,
    };
    let pair = Pair {
        rule: CLASH,
        message,
        between: [first.at.to_string(), second.at.to_string()],
    };
    (finding, pair)
}

fn unread(message: String, remediation: String) -> Finding {
    Finding {
        rule: UNREAD,
        severity: Severity::Error,
        obligation: None,
        path: CONSUMER.to_string(),
        line: 0,
        column: 0,
        message,
        remediation,
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scheme(name: &str, pattern: &str, namespace: &str) -> Scheme {
        Scheme {
            name: name.to_string(),
            pattern: pattern.to_string(),
            namespace: namespace.to_string(),
        }
    }

    fn corpus(path: &str, schemes: Vec<Scheme>) -> Corpus {
        Corpus {
            path: path.to_string(),
            lock: Lock::Read {
                digest: Some(format!("sha256:{path}")),
                schemes,
            },
        }
    }

    fn found(here: &str, corpora: Vec<Corpus>) -> Found {
        Found {
            here: here.to_string(),
            corpora,
            skipped: Vec::new(),
            lockless: Vec::new(),
            file: File::Absent,
            listing: "sha256:listing".to_string(),
        }
    }

    /// The HW-DR-0099 case: namespace `H` with a pattern that spells
    /// `HW-DR-0001`, against namespace `HW`.
    fn three() -> Vec<Corpus> {
        vec![
            corpus("a", vec![scheme("one", "{namespace}W-DR-{seq:04d}", "H")]),
            corpus("b", vec![scheme("two", "{namespace}-DR-{seq:04d}", "HW")]),
            corpus(
                "c",
                vec![scheme("three", "{namespace}-DR-{seq:04d}", "BETA")],
            ),
        ]
    }

    #[test]
    fn a_run_with_no_found_set_compares_nothing_and_joins_nothing() {
        let read = read(None);
        assert!(read.findings.is_empty() && read.inputs.is_empty() && read.pairs.is_empty());
    }

    #[test]
    fn both_corpora_of_a_clash_report_one_sentence_and_a_third_reports_none() {
        let from_a = read(Some(&found("a", three())));
        let from_b = read(Some(&found("b", three())));
        let from_c = read(Some(&found("c", three())));
        assert_eq!(from_a.findings.len(), 1, "{:?}", from_a.findings);
        assert_eq!(from_a.findings, from_b.findings);
        assert_eq!(from_a.pairs, from_b.pairs);
        assert_eq!(from_a.pairs[0].between, ["a".to_string(), "b".to_string()]);
        let message = &from_a.findings[0].message;
        for named in ["`a`", "`b`", "one", "two", "`H`", "`HW`"] {
            assert!(message.contains(named), "{named} in {message}");
        }
        assert!(!message.contains("`c`"), "{message}");
        assert!(from_c.findings.is_empty(), "{:?}", from_c.findings);
    }

    #[test]
    fn every_other_lock_and_the_set_join_the_read_set_with_a_digest() {
        let read = read(Some(&found("a", three())));
        let paths: Vec<&str> = read
            .inputs
            .iter()
            .map(|input| input.path.as_str())
            .collect();
        assert_eq!(
            paths,
            [
                SET,
                "repository:b/.headwater/taxonomy.lock",
                "repository:c/.headwater/taxonomy.lock"
            ]
        );
        assert!(read.inputs.iter().all(|input| input.digest.is_some()));
    }

    #[test]
    fn a_lock_that_did_not_read_and_a_declaration_with_no_lock_are_each_named() {
        let mut set = found(
            "a",
            vec![
                corpus("a", Vec::new()),
                Corpus {
                    path: "b".to_string(),
                    lock: Lock::Unread {
                        digest: None,
                        why: "it is empty".to_string(),
                    },
                },
            ],
        );
        set.lockless = vec!["d".to_string()];
        set.file = File::Unread {
            digest: None,
            why: "`skip` is not a list".to_string(),
        };
        let read = read(Some(&set));
        let messages: Vec<&str> = read
            .findings
            .iter()
            .map(|finding| finding.message.as_str())
            .collect();
        assert_eq!(messages.len(), 3, "{messages:?}");
        assert!(read.findings.iter().all(|finding| finding.rule == UNREAD));
        assert!(messages[0].contains(FILE) && messages[0].contains("`skip` is not a list"));
        assert!(messages[1].contains("`d/.headwater/taxonomy.yml`"));
        assert!(messages[2].contains("`b`") && messages[2].contains("it is empty"));
    }

    #[test]
    fn a_path_reads_the_same_however_an_entry_spells_it() {
        for (written, read) in [
            ("a/b/", "a/b"),
            ("./a", "a"),
            (".", "."),
            ("./", "."),
            (" a ", "a"),
        ] {
            assert_eq!(normal(written), read, "{written}");
        }
    }
}
