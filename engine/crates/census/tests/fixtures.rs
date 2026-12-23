// SPDX-License-Identifier: Apache-2.0
//! The walker's fixture tree, and the census of this repository.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! asks for the first by name: the census walker "ships with a fixture tree of
//! the pathological cases". The tree under `fixtures/walk/` is that, and the
//! recorded census beside it is what the walk must make of it.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-census --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change, and for
//! this crate a blessed fixture is a change to the denominator.

use headwater_census::census::{self, Detail, Outcome};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::{Corpus, Exclusion};
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

fn blessing() -> bool {
    std::env::var_os("HEADWATER_BLESS").is_some()
}

fn compare(recorded: &Path, actual: &str) {
    if blessing() {
        std::fs::write(recorded, actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(recorded).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            recorded.display()
        )
    });
    assert_eq!(
        expected,
        actual,
        "\nthe census no longer matches {}",
        recorded.display()
    );
}

fn load_map(path: &Path) -> Mapping {
    let source =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    headwater_yaml::load(&source)
        .unwrap_or_else(|errors| panic!("{}: {:?}", path.display(), errors))
        .value
        .as_map()
        .unwrap_or_else(|| panic!("{} is not a mapping", path.display()))
        .clone()
}

/// The pathological tree, every row recorded.
///
/// Every case here is one way a walk can lose a file without failing. The
/// recorded file is the whole assertion, because the thing under test is what
/// the walk *reports*, and a hand-written assertion per case would let a new
/// case arrive with no report at all.
#[test]
fn the_pathological_tree_walks_to_the_recorded_census() {
    let corpus = Corpus::new(fixtures_dir(), "walk").excluding(vec![Exclusion::new(
        "walk/excluded/**",
        "a declared exclusion, so that the fixture tree has one",
    )]);
    let taxonomy = Taxonomy::read(&load_map(&fixtures_dir().join("walk.taxonomy.yml")))
        .expect("the fixture taxonomy reads");

    let taken = census::take(&corpus, &taxonomy);

    // Every file, and no directory. A directory is not a file, and a walk that
    // counted one would inflate the denominator instead of shrinking it, which
    // is the same defect with the opposite sign.
    assert!(
        !taken.rows.iter().any(|row| row.path == "walk/nested"
            || row.path == "walk/directory.md"
            || row.path == "walk/spec"),
        "a directory reached the census"
    );

    compare(
        &fixtures_dir().join("walk.census"),
        &taken.render(Detail::EveryRow),
    );
}

/// This repository, typed by the taxonomy that types it.
///
/// M1 exists to put the real corpus in front of the code, and this is the live
/// half of that: the corpus of this repository walks, and the walk reaches it.
/// It records nothing. Until #2328 a file beside this one held every row, and
/// every pull request that added a document moved it, so two that each added
/// the next document of one shelf conflicted in the merge queue. HW-DR-0154
/// states what stopped being asserted with it.
///
/// What each outcome looks like is recorded over the frozen tree, in
/// `the_pathological_tree_walks_to_the_recorded_census`.
#[test]
fn this_repository_walks_to_more_than_forty_files_and_types_most_of_them() {
    let root = repository_root();
    let taken = census::take(&corpus_of(&root), &resolved_taxonomy(&root));

    assert!(
        taken.rows.len() > 40,
        "only {} files under docs/, which is fewer than this repository has",
        taken.rows.len()
    );
    let of = |class: &str| {
        taken
            .rows
            .iter()
            .filter(|row| row.outcome.class() == class)
            .count()
    };
    assert!(
        of("typed") > 40,
        "only {} of {} files are typed, so the taxonomy no longer reaches this corpus",
        of("typed"),
        taken.rows.len()
    );
    // Neither outcome has a legitimate member here: a document that does not
    // open, and a symlink that the walk does not follow.
    assert_eq!((of("unreadable"), of("unwalkable")), (0, 0));
}

/// No recorded fixture is a list of the documents of this repository.
///
/// The merge queue builds `main` and each queued pull request into one tree. A
/// record with one row for each document takes two rows at one position when
/// two pull requests each add the next document of a numbered shelf. Git
/// cannot order them, and the queue ejects the second pull request (#2328).
/// So the recorded outcomes are read over the frozen tree under
/// `fixtures/walk/`, and no file that a live run records may name the
/// documents of this repository one by one.
///
/// A recorded file may still cite a few documents, as the comments of the
/// resolved taxonomy do. The ceiling separates those from a list: the largest
/// count was 12 on 2026-12-15, and the list that #2328 removed from the graph
/// crate named 156.
#[test]
fn no_recorded_fixture_lists_the_documents_of_this_repository() {
    const CEILING: usize = 25;
    let root = repository_root();
    let taken = census::take(&corpus_of(&root), &resolved_taxonomy(&root));
    // The typed rows alone. The exception list of the document parser names each
    // file that does not parse, and a new document that parses adds no row.
    let paths: Vec<String> = taken
        .rows
        .iter()
        .filter(|row| matches!(row.outcome, Outcome::Typed { .. }))
        .map(|row| row.path.clone())
        .collect();
    let minted: Vec<String> = claimed_identifiers(&root);
    assert!(
        paths.len() > CEILING && minted.len() > CEILING,
        "{} paths and {} claims, so no list can pass the ceiling and this proves nothing",
        paths.len(),
        minted.len()
    );

    let mut read = 0;
    let mut lists = Vec::new();
    for entry in std::fs::read_dir(root.join("engine/crates")).expect("the crates") {
        // Every file under `fixtures/`, at any depth and whatever its name: a
        // list recorded as `corpus.census`, under another name or in a
        // directory below conflicts the same way. A fixture tree names its own
        // documents, which are not this repository's, so it stays far below the
        // ceiling.
        let mut pending = vec![entry.expect("a crate").path().join("fixtures")];
        while let Some(dir) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries {
                let path = entry.expect("a fixture").path();
                if path.is_dir() {
                    pending.push(path);
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                read += 1;
                for (what, names) in [("paths", &paths), ("identifiers", &minted)] {
                    let named = names.iter().filter(|name| text.contains(*name)).count();
                    if named > CEILING {
                        lists.push(format!("{} names {named} {what}", path.display()));
                    }
                }
            }
        }
    }
    assert!(read > 0, "no recorded fixture was read");
    assert!(
        lists.is_empty(),
        "a recorded fixture lists the documents of this repository, so two pull \
         requests that each add a document conflict on it in the merge queue. \
         Record the case over a frozen fixture tree instead (HW-DR-0154): {lists:#?}"
    );
}

/// The rows are in path order.
///
/// A reader compares two reports of `headwater check` line by line, and a
/// recorded form of the rows merges only where each row has one place. An
/// unordered walk gives a report that moves for no reason a reader could
/// predict. This is the only tree large enough to show an order that the walk
/// did not sort.
#[test]
fn the_census_rows_are_in_path_order() {
    let root = repository_root();
    let taken = census::take(&corpus_of(&root), &resolved_taxonomy(&root));

    let paths: Vec<&str> = taken.rows.iter().map(|row| row.path.as_str()).collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted, "the census rows are not in path order");
}

/// No generated document carries a merge attribute, because none is a fold.
///
/// Before [#1058](https://github.com/headwater-ai/headwater/issues/1058) a
/// generated document opened with a count of the shelf below it, and
/// `.gitattributes` named each one. The count is gone, and 1058-a measured
/// every generated file of this repository merging as text to the bytes
/// `headwater generate` writes over the merged tree. So a `-merge` on one would
/// stop every pair of branches that each add a document, for nothing.
///
/// Both directions are held. A generated document that the census reports
/// carries no merge attribute in `.gitattributes`, and every `-merge` line
/// there names a path that some producer writes as a fold, which
/// `headwater derived` computes.
#[test]
fn no_generated_document_is_declared_unmergeable() {
    let root = repository_root();
    let taken = census::take(&corpus_of(&root), &resolved_taxonomy(&root));

    let attributes =
        std::fs::read_to_string(root.join(".gitattributes")).expect("the attributes file");
    let declared: Vec<&str> = attributes
        .lines()
        .filter(|line| !line.starts_with('#') && line.split_whitespace().nth(1) == Some("-merge"))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(
        !declared.is_empty(),
        "no path is declared `-merge`, so this proves nothing"
    );

    let generated: Vec<&str> = taken
        .rows
        .iter()
        .filter(|row| row.outcome.class() == "generated")
        .map(|row| row.path.as_str())
        .collect();
    assert!(
        !generated.is_empty(),
        "the census reports no generated document, so this proves nothing"
    );
    let refused: Vec<&&str> = generated
        .iter()
        .filter(|path| declared.contains(*path))
        .collect();
    assert!(
        refused.is_empty(),
        "these generated documents are one record per entity and still refuse \
         every merge, so two branches that each add a document always stop: {refused:#?}"
    );

    let population = headwater_census::derived::population(&root);
    let folds: Vec<&str> = population
        .members
        .iter()
        .filter(|member| member.shape == headwater_census::derived::Shape::Fold)
        .map(|member| member.path.as_str())
        .collect();
    let stale: Vec<&&str> = declared
        .iter()
        .filter(|path| !folds.contains(*path))
        .collect();
    assert!(
        stale.is_empty(),
        "these are declared `-merge` and no producer writes them as a fold: {stale:#?}"
    );
}

/// No page under `site/` is declared unmergeable, and none carries a measured figure.
///
/// Until #1273 `tools/site/refresh-figures.sh` wrote a measured number into
/// every `data-figure` element of the committed pages. Each such page held a
/// fold, so `.gitattributes` declared it `-merge`, and every pull request that
/// added a document conflicted with every other one on the same pages. The
/// refresh now fills an assembled copy when the site is published, so the
/// committed pages carry empty markers and are hand-written text.
///
/// Both halves are held here. A `-merge` line left on a page refuses a merge of
/// text somebody edits by hand. A value written into a committed marker brings
/// the fold back, and two branches that move one figure to one value merge to
/// a number true of neither.
#[test]
fn no_page_under_site_is_declared_unmergeable_or_carries_a_figure() {
    let root = repository_root();

    let mut pages = Vec::new();
    collect_html(&root.join("site"), &root, &mut pages);
    pages.sort();
    assert!(
        pages.len() > 5,
        "only {} pages under site/, so this proves nothing",
        pages.len()
    );

    let marked: Vec<&String> = pages
        .iter()
        .filter(|page| {
            std::fs::read_to_string(root.join(page))
                .expect("a page")
                .contains("data-figure=")
        })
        .collect();
    assert!(
        !marked.is_empty(),
        "no page under site/ carries a figure marker, so this proves nothing"
    );

    let attributes =
        std::fs::read_to_string(root.join(".gitattributes")).expect("the attributes file");
    let declared: Vec<&str> = attributes
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter(|line| {
            line.split_whitespace()
                .skip(1)
                .any(|attribute| attribute == "-merge" || attribute.starts_with("merge="))
        })
        .filter_map(|line| line.split_whitespace().next())
        .filter(|path| path.starts_with("site/"))
        .collect();
    assert!(
        declared.is_empty(),
        "these pages under site/ carry a merge attribute, so a merge of \
         hand-written text is refused: {declared:#?}"
    );

    let filled: Vec<&&String> = marked
        .iter()
        .filter(|page| {
            let text = std::fs::read_to_string(root.join(page.as_str())).expect("a page");
            text.split("data-figure=\"").skip(1).any(|rest| {
                let after = rest.split_once('>').map_or("", |(_, after)| after);
                !after.starts_with('<')
            })
        })
        .collect();
    assert!(
        filled.is_empty(),
        "these committed pages carry a measured figure; run \
         `sh tools/site/refresh-figures.sh --blank`: {filled:#?}"
    );
}

/// Every `.html` file under a directory, as a path relative to the root.
fn collect_html(dir: &Path, root: &Path, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_html(&path, root, found);
        } else if path.extension().is_some_and(|it| it == "html") {
            found.push(
                path.strip_prefix(root)
                    .expect("a path under the root")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
}

/// The census and the parser's exception list are two accounts of one corpus.
///
/// [#44](https://github.com/headwater-ai/headwater/issues/44) says they must not
/// disagree. They are not the same list and they should not be: the parser
/// records what it could not read, and the census records what became of every
/// file, including the files that no shelf claims and the files a declared
/// exclusion covers. The agreement that has to hold is one implication in each
/// direction.
#[test]
fn the_census_and_the_parsers_exception_list_agree() {
    let root = repository_root();
    let taken = census::take(&corpus_of(&root), &resolved_taxonomy(&root));

    // The parser's fixture, read from where it lives. A copy here would be a
    // second record of one fact, and the two would drift.
    let exceptions = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../doc/fixtures/corpus.exceptions"),
    )
    .expect("the parser's exception list");
    let refused: Vec<&str> = exceptions
        .lines()
        .filter(|line| !line.starts_with(' ') && !line.is_empty())
        .collect();
    assert!(
        !refused.is_empty(),
        "the parser refuses nothing, so this proves nothing"
    );

    for path in &refused {
        let row = taken
            .rows
            .iter()
            .find(|row| row.path == *path)
            .unwrap_or_else(|| {
                panic!("{path} is refused by the parser and absent from the census")
            });
        // A file the parser cannot read may never come back typed. Which of the
        // other outcomes it carries is the census's judgment, not the parser's.
        assert!(
            !matches!(row.outcome, Outcome::Typed { .. }),
            "{path} is typed in the census and refused by the parser"
        );
    }

    // And the other direction: an unreadable row is a file the parser refused,
    // so a new one cannot appear here without appearing there too.
    for row in &taken.rows {
        if matches!(row.outcome, Outcome::Unreadable(_)) {
            assert!(
                refused.contains(&row.path.as_str()),
                "{} is unreadable in the census and absent from the parser's list",
                row.path
            );
        }
    }
}

// --- this repository, resolved -----------------------------------------------
//
// `headwater-resolve` reads the consumer declaration, resolves the package plus
// the bundle plus the overlay, and hands back both halves: what to walk, and
// the taxonomy to walk it with. It replaced the stand-in that this crate used
// to carry.

/// Every identifier that the claim store of this repository holds.
fn claimed_identifiers(root: &Path) -> Vec<String> {
    std::fs::read_dir(root.join(".headwater/ids"))
        .expect("the claim store")
        .flat_map(|scheme| {
            std::fs::read_dir(scheme.expect("a scheme").path()).expect("the claims of a scheme")
        })
        .map(|claim| {
            let name = claim.expect("a claim").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect()
}

fn repository(root: &Path) -> headwater_resolve::Repository {
    headwater_resolve::repository(root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)))
}

fn resolved_taxonomy(root: &Path) -> Taxonomy {
    Taxonomy::read(&repository(root).resolution.taxonomy).expect("the resolved taxonomy reads")
}

fn corpus_of(root: &Path) -> Corpus {
    let consumer = repository(root).consumer;
    Corpus::declared(root, &consumer.corpus_roots, &consumer.exclusions)
}

// --- the whole derived-artifact population ------------------------------------
//
// The two cases above hold two halves of one population against `.gitattributes`,
// each half enumerated from one producer. They are the right shape and they
// cover 15 of the 24 paths that carry the attribute. The three cases below hold
// the whole of it, from `headwater_census::derived`, which enumerates every
// producer by that producer's own rule.
//
// [#676](https://github.com/headwater-ai/headwater/issues/676) is the reason
// they exist, and the reason is not that the two above were wrong. It is that
// three separate hand-written statements of this one population disagreed in
// one tree at one commit, by 18 and by 3.

/// The computed population and `.gitattributes` agree, in both directions.
///
/// This generalizes `the_generated_documents_are_declared_unmergeable` and
/// over all three producers rather than replacing it. That case holds one
/// producer's rule against the attribute; this holds the union, so a producer
/// output that belongs to no single rule can no longer be missed.
#[test]
fn every_producer_output_is_declared_and_every_declared_path_has_a_producer() {
    let root = repository_root();
    let population = headwater_census::derived::population(&root);

    assert!(
        population.outputs.len() > 5,
        "only {} producer outputs, so this proves nothing: a rule has stopped \
         matching and the report would be silently short",
        population.outputs.len()
    );
    for producer in headwater_census::derived::PRODUCERS {
        // This tree declares no export built at publish time, so `export`
        // claims nothing here by design. `a_marked_file_goes_to_the_verb_its_marker_names`
        // below and `cli/tests/export.rs` hold its rule on trees that do.
        if *producer == headwater_census::derived::Producer::Export {
            continue;
        }
        assert!(
            population
                .outputs
                .iter()
                .any(|output| output.producer == *producer),
            "`{}` claims no file of this tree, so its rule ({}) no longer \
             matches and this case proves nothing about it",
            producer.command(),
            producer.rule()
        );
    }

    assert!(
        population.undeclared.is_empty(),
        "a producer writes these and no `merge=headwater-regenerate` covers \
         them, so two branches that move one to the same value merge it \
         silently: {:#?}",
        population.undeclared
    );
    assert!(
        population.unproduced.is_empty(),
        "these declare `merge=headwater-regenerate` and no producer writes \
         them, so the declaration refuses a merge of hand-written text: {:#?}",
        population.unproduced
    );
}

/// A gitignored producer output does not reach the population as undeclared.
///
/// This is the #817 fixture: `.headwater/site-deploy/` is build output,
/// `.gitignore` excludes it, and no `merge=headwater-regenerate` declaration
/// can ever cover a path nothing commits. Watched failing against the unfixed
/// `collect`, which walked the filesystem with no regard for `.gitignore` and
/// reported the marker file here as undeclared — the exact shape quoted in the
/// issue, reproduced with a scratch tree in place of a locally built site.
#[test]
fn a_gitignored_producer_output_is_not_undeclared() {
    let root = TempTree::new("gitignored");
    root.git_init();
    root.write(".gitattributes", "");
    root.write(".gitignore", "build-preview/\n");
    root.write(
        "build-preview/corpus.json",
        &format!(
            "{{\n  {},\n  \"documents\": []\n}}\n",
            headwater_mark::marker_member("site_deploy")
        ),
    );

    let population = headwater_census::derived::population(root.path());

    assert!(
        population.undeclared.is_empty(),
        "a gitignored producer output reached the population as undeclared, so \
         a tree that has been locally built once would redden a clean \
         checkout's suite too: {:#?}",
        population.undeclared
    );
}

/// The same rule holds for one gitignored file, not a whole ignored directory.
///
/// Done-when clause 4 of #817 asks that the fix be the ignore rule and not a
/// name: a second gitignored, marker-bearing file anywhere in the tree must
/// not reopen this. A directory-only exclusion would pass the case above and
/// fail this one, so the two together are the generalization the issue asks
/// for.
#[test]
fn a_second_gitignored_marker_bearing_file_does_not_reopen_this() {
    let root = TempTree::new("gitignored-file");
    root.git_init();
    root.write(".gitattributes", "");
    root.write(".gitignore", "scratch.json\n");
    root.write(
        "scratch.json",
        &format!(
            "{{\n  {},\n  \"documents\": []\n}}\n",
            headwater_mark::marker_member("site_deploy")
        ),
    );

    let population = headwater_census::derived::population(root.path());

    assert!(
        population.undeclared.is_empty(),
        "an individually gitignored file, not a whole ignored directory, \
         reached the population as undeclared: {:#?}",
        population.undeclared
    );
}

/// No prose of this repository states the size of the population as a number.
///
/// This is the case the issue is actually about. Every hand statement of this
/// population has been wrong, and at the commit this case was written three of
/// them disagreed at once: [HW-DR-0049](../../../../docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md)'s
/// consequence clause said six, `.githooks/merged-fold-check`'s header said
/// twenty-one, and `.gitattributes` held twenty-four. A count restated by hand
/// is the defect, so the remedy is that no hand states one: each of the three
/// sentences names the verb that computes it instead.
///
/// # The vocabulary is generated, and the first draft of this case was the
/// # defect one level up
///
/// That draft held a hand-written list of number words. It carried `six`,
/// `seven`, `twenty-one` and thirteen others, and it was missing `four`,
/// `eight`, `nine`, `twenty-two` and `twenty-six`. So a case written to forbid
/// a hand-maintained count was keyed on a hand-maintained list, and a later
/// writer who chose an unlisted word would have passed it. That is the shape of
/// [#676](https://github.com/headwater-ai/headwater/issues/676) itself.
///
/// [`cardinals`] generates the vocabulary from the morphemes of English rather
/// than listing the words. Nine units, ten teens, eight tens and the compounds
/// of the last two give every cardinal below one hundred, plus the scale words
/// above it. A digit is caught by its own rule, so no spelling of a number gets
/// through by being written the other way.
#[test]
fn no_statement_of_the_population_carries_a_count() {
    let root = repository_root();
    // (file, the words that locate the sentence stating the population)
    let statements = [
        (
            "docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md",
            "keep their folds",
        ),
        (".githooks/merged-fold-check", "declares"),
        (".gitattributes", "Measured rather than assumed"),
    ];
    let vocabulary = cardinals();
    for (path, locator) in statements {
        let text =
            std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let sentence = text
            .lines()
            .find(|line| line.contains(locator))
            .unwrap_or_else(|| {
                panic!(
                    "{path} no longer carries a line saying {locator:?}, so this \
                     case no longer reads the sentence it was written for"
                )
            });
        let counted: Vec<String> = words_of(sentence)
            .into_iter()
            .filter(|word| vocabulary.contains(word) || word.chars().all(|c| c.is_ascii_digit()))
            .collect();
        assert!(
            counted.is_empty(),
            "{path} states the size of the derived-artifact population by hand, \
             as {counted:?}. Every hand statement of it has been wrong. Name \
             `headwater derived` instead:\n  {sentence}"
        );
        assert!(
            sentence.contains("headwater derived"),
            "{path} states the population and does not name the verb that \
             computes it, so a reader has nothing to check it against:\n  {sentence}"
        );
    }
}

/// Every cardinal number word of English below one hundred, and the scale words.
///
/// Generated from the morphemes rather than listed, because a list of number
/// words is the defect this file is about. The three words that were actually
/// wrong in this tree are asserted present below, so a generator that stopped
/// generating reddens rather than passing everything.
fn cardinals() -> std::collections::BTreeSet<String> {
    const UNITS: [&str; 9] = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    const TEENS: [&str; 10] = [
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    const SCALES: [&str; 4] = ["zero", "hundred", "thousand", "million"];

    let mut words: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for word in UNITS.iter().chain(TEENS.iter()).chain(SCALES.iter()) {
        words.insert((*word).to_string());
    }
    for ten in TENS {
        words.insert(ten.to_string());
        for unit in UNITS {
            words.insert(format!("{ten}-{unit}"));
        }
    }
    assert_eq!(
        words.len(),
        9 + 10 + 4 + 8 + 8 * 9,
        "the generator no longer produces every cardinal below one hundred"
    );
    for wrong in ["six", "twenty-one", "twenty-four", "four", "eight", "nine"] {
        assert!(
            words.contains(wrong),
            "the generated vocabulary is missing {wrong}, which is a form a hand \
             count of this population has been or could be written in"
        );
    }
    words
}

/// The prose words of a line, with the spans that hold no prose removed.
///
/// A code span quotes a path or a command and a Markdown link target holds an
/// identifier, and neither is a statement about the population. `#676` inside a
/// link is a name rather than a count, and reading it as one would force every
/// sentence here to cite nothing.
fn words_of(line: &str) -> Vec<String> {
    let mut prose = String::new();
    let mut in_code = false;
    let mut in_link = false;
    for c in line.chars() {
        match c {
            '`' => in_code = !in_code,
            '[' => in_link = true,
            ')' if in_link => in_link = false,
            _ if in_code || in_link => {}
            _ => prose.push(c),
        }
    }
    prose
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// A planted producer output is found by a producer's rule, not by a list.
///
/// The tree of this repository agrees in both directions, which is the correct
/// answer and is why it is not evidence. The original witness the issue named
/// is gone too: `site/index.html` and `site/proof/index.html` carried no
/// attribute when [#676](https://github.com/headwater-ai/headwater/issues/676)
/// was filed, and #720 declared them. So the disagreement is provoked here, in
/// both directions at once.
///
/// The load of this case is the unedited verb. Nothing in
/// `headwater_census::derived` names `docs/planted/README.md`. The projection
/// layer writes every file that carries the generated-file marker, the planted
/// file carries one, and that is the whole reason it is reported. A rule that read a list would report nothing here.
#[test]
fn a_planted_producer_output_and_a_planted_orphan_are_both_reported() {
    let Some(root) = TempTree::outside("planted") else {
        return;
    };
    root.write(
        ".gitattributes",
        "# a comment naming merge=headwater-regenerate, which is not a declaration\n\
         docs/shelf/README.md merge=headwater-regenerate\n\
         docs/nobody/README.md merge=headwater-regenerate\n",
    );
    // Produced and declared: neither direction reports it.
    root.write(
        "docs/shelf/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n# A shelf\n",
    );
    // Produced by the projection layer and declared by nothing.
    root.write(
        "docs/planted/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n# A planted shelf\n\n426 documents\n",
    );
    // Declared and written by no producer.
    // (no file at docs/nobody/README.md, and a file there with no marker would
    // read the same way)

    let population = headwater_census::derived::population(root.path());

    assert_eq!(
        population
            .undeclared
            .iter()
            .map(|output| (output.path.as_str(), output.producer))
            .collect::<Vec<_>>(),
        vec![(
            "docs/planted/README.md",
            headwater_census::derived::Producer::Generate
        )],
        "a file the projection layer writes carries no attribute and the report \
         missed it, or it named the wrong producer"
    );
    assert_eq!(
        population.unproduced,
        vec!["docs/nobody/README.md".to_string()],
        "a declared path that no producer writes was not reported"
    );
    assert!(!population.agrees(), "the report claims the tree agrees");

    let rendered = population.render(headwater_paint::ColorMode::Plain);
    for expected in [
        "docs/planted/README.md",
        "docs/nobody/README.md",
        "headwater generate",
    ] {
        assert!(
            rendered.contains(expected),
            "the report does not name {expected}:\n{rendered}"
        );
    }
}

/// A hand-built page under `site/` is written by no producer, blank markers or not.
///
/// Before #1273 the figure refresh substituted measured numbers into the
/// committed pages, and a page that carried a `data-figure` element was a fold
/// that needed `-merge`. The refresh now fills an assembled copy at publish
/// time, and the committed page holds only empty markers, so it merges as the
/// text it is. A tree that still holds `tools/site/refresh-figures.sh` is asked
/// no attribute for the page.
#[test]
fn a_page_under_site_whose_figures_are_blank_is_claimed_by_no_producer() {
    let Some(root) = TempTree::outside("blank-figures") else {
        return;
    };
    root.write("tools/site/refresh-figures.sh", "#!/bin/sh\n");
    root.write(".gitattributes", "# no merge attribute anywhere\n");
    root.write(
        "site/index.html",
        "<p><span data-figure=\"census.seen\"></span> documents</p>\n",
    );

    let population = headwater_census::derived::population(root.path());

    assert!(
        population
            .outputs
            .iter()
            .all(|output| output.path != "site/index.html"),
        "a page under site/ is still claimed by a producer: {:?}",
        population.outputs
    );
    assert!(
        population.undeclared.is_empty(),
        "the verb asks -merge of a hand-built page: {:?}",
        population.undeclared
    );
    assert!(population.agrees(), "the tree does not agree");
}

/// A recorded fixture is a member only where its opening states a fold.
///
/// This is the rule that separates a file that opens with a corpus-wide count
/// (the recorded `corpus.checks` had that shape until #1251 deleted it) from
/// one that holds a record for each entity, as `corpus.census` did until #2328
/// deleted it. HW-DR-0049 decomposed the second so that it merges, and a
/// decomposed artifact that declared the driver would refuse a merge it is
/// built to take. The tree below is synthetic, so it names both.
#[test]
fn a_decomposed_recorded_fixture_is_not_a_member_and_a_folded_one_is() {
    let Some(root) = TempTree::outside("folds") else {
        return;
    };
    root.write(".gitattributes", "");
    root.write(
        "engine/crates/check/fixtures/corpus.totals",
        "491 seen, 321 classified\n  a finding\n",
    );
    root.write(
        "engine/crates/lock/fixtures/corpus.lock",
        "headwater/standard 4.3.0\nsha256:abcdef\n",
    );
    root.write(
        "engine/crates/census/fixtures/corpus.census",
        "docs/LICENSE\n  not a document\n",
    );

    let population = headwater_census::derived::population(root.path());
    let claimed: Vec<&str> = population
        .outputs
        .iter()
        .map(|output| output.path.as_str())
        .collect();
    assert_eq!(
        claimed,
        vec![
            "engine/crates/check/fixtures/corpus.totals",
            "engine/crates/lock/fixtures/corpus.lock"
        ],
        "the fold rule claimed the wrong recorded fixtures"
    );
}

/// Every row of the shapes table that names a file has a member in the report.
///
/// This is the guard on the whole change, and it is the same shape as the
/// `for producer in PRODUCERS` loop above. A row that silently stops being
/// reported leaves the report short in a way nothing prints, and three of the
/// four rows had no member at all in the population `headwater derived`
/// computed before this case existed: the two append-only stores are written
/// by no producer, and the two decomposed recorded fixtures are excluded by
/// the fold rule. So the reported set is wider than the population, and this
/// case is what holds it wide.
#[test]
fn every_shape_that_names_a_file_has_a_member_of_this_tree() {
    let root = repository_root();
    let population = headwater_census::derived::population(&root);

    for shape in headwater_census::derived::SHAPES {
        assert!(
            population
                .members
                .iter()
                .any(|member| member.shape == *shape),
            "no path of this tree has the shape {:?} ({}), so that row of \
             `The shapes a record takes` has stopped being reported and the \
             report is short in a way nothing prints",
            shape,
            shape.row()
        );
    }

    assert!(
        population.members.len() > population.outputs.len(),
        "the reported set ({}) is no wider than the computed population ({}), \
         so the paths that no producer writes have dropped out of it",
        population.members.len(),
        population.outputs.len()
    );
}

/// This tree agrees, which is the correct answer and is why it is not evidence.
#[test]
fn no_path_of_this_tree_carries_an_attribute_that_is_not_its_shapes_treatment() {
    let root = repository_root();
    let population = headwater_census::derived::population(&root);

    let mismatched: Vec<String> = population
        .members
        .iter()
        .filter_map(|member| {
            member
                .disagreement()
                .map(|cost| format!("{} ({:?}): {cost}", member.path, member.treatment))
        })
        .collect();
    assert!(
        mismatched.is_empty(),
        "a path carries a merge attribute that its shape does not take: {mismatched:#?}"
    );
    assert!(
        population.unreadable.is_empty(),
        "a line of `.gitattributes` carries a merge attribute this reader \
         cannot expand, so the rule passes over it in silence: {:#?}",
        population.unreadable
    );
}

/// All six disagreements, provoked in one planted tree.
///
/// The fourth of them is the one nothing in this repository could see before
/// this case. A fold declared `merge=union` has an attribute, so the
/// `undeclared` direction stays silent, and a producer writes it, so the
/// `unproduced` direction stays silent too. What `union` then does is
/// interleave two folds into a value that was true on neither branch.
///
/// The tree of this repository provokes none of the six, which is the correct
/// answer for it and is the whole reason this case plants a tree.
#[test]
fn every_disagreement_between_a_shape_and_a_treatment_is_reported() {
    use headwater_census::derived::{Shape, Treatment};

    let Some(root) = TempTree::outside("shapes") else {
        return;
    };
    root.write(
        ".gitattributes",
        "store/appended.jsonl merge=headwater-regenerate\n\
         engine/crates/a/fixtures/corpus.a merge=headwater-regenerate\n\
         engine/crates/b/fixtures/corpus.b merge=union\n\
         docs/interleaved/README.md merge=union\n\
         engine/crates/ok/fixtures/corpus.ok merge=headwater-regenerate\n\
         store/ok.jsonl merge=union\n",
    );
    // Row 1, declared for regeneration: no producer rewrites an append store.
    root.write("store/appended.jsonl", "{\"a\":1}\n{\"a\":2}\n");
    // Row 1, declared nothing: every parallel append conflicts.
    root.write("store/conflicting.jsonl", "{\"b\":1}\n");
    // Row 2, declared for regeneration: the driver refuses the merge it takes.
    root.write(
        "engine/crates/a/fixtures/corpus.a",
        "docs/x.md\n  a record\n",
    );
    // Row 2, declared union: two record streams interleave out of order.
    root.write(
        "engine/crates/b/fixtures/corpus.b",
        "docs/y.md\n  a record\n",
    );
    // A fold declared union: the worst of the six, and nothing reported it.
    root.write(
        "docs/interleaved/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n48 decisions\n",
    );
    // A fold declared nothing: the direction the verb already reported.
    root.write(
        "docs/silent/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n12 decisions\n",
    );
    // The three that agree.
    root.write(
        "engine/crates/ok/fixtures/corpus.ok",
        "426 seen\n  a finding\n",
    );
    root.write("store/ok.jsonl", "{\"c\":1}\n");
    root.write(
        "engine/crates/c/fixtures/corpus.c",
        "docs/z.md\n  a record\n",
    );

    let population = headwater_census::derived::population(root.path());
    let found: Vec<(&str, Shape, Treatment)> = population
        .members
        .iter()
        .filter(|member| member.disagreement().is_some())
        .map(|member| (member.path.as_str(), member.shape, member.treatment))
        .collect();

    assert_eq!(
        found,
        vec![
            ("docs/interleaved/README.md", Shape::Fold, Treatment::Union),
            ("docs/silent/README.md", Shape::Fold, Treatment::Unset),
            (
                "engine/crates/a/fixtures/corpus.a",
                Shape::RecordPerEntity,
                Treatment::Regenerate
            ),
            (
                "engine/crates/b/fixtures/corpus.b",
                Shape::RecordPerEntity,
                Treatment::Union
            ),
            (
                "store/appended.jsonl",
                Shape::IndependentLines,
                Treatment::Regenerate
            ),
            (
                "store/conflicting.jsonl",
                Shape::IndependentLines,
                Treatment::Unset
            ),
        ],
        "the six disagreements were not all reported, or a path that agrees \
         was reported as one:\n{}",
        population.render(headwater_paint::ColorMode::Plain)
    );
    assert!(!population.agrees(), "the report claims the tree agrees");

    // The three agreeing paths are members and carry no finding.
    for path in [
        "engine/crates/ok/fixtures/corpus.ok",
        "store/ok.jsonl",
        "engine/crates/c/fixtures/corpus.c",
    ] {
        let member = population
            .members
            .iter()
            .find(|member| member.path == path)
            .unwrap_or_else(|| {
                panic!(
                    "{path} is not in the report:\n{}",
                    population.render(headwater_paint::ColorMode::Plain)
                )
            });
        assert!(
            member.disagreement().is_none(),
            "{path} agrees with its shape and was reported as a disagreement"
        );
    }
}

/// The report names the row, the legitimate treatment, and the rebuild command.
///
/// One file of each shape, which is what the contract asks for.
#[test]
fn the_report_names_the_row_the_treatment_and_the_rebuild_for_one_file_of_each_shape() {
    let Some(root) = TempTree::outside("render") else {
        return;
    };
    root.write(
        ".gitattributes",
        "store/readings.jsonl merge=union\n\
         docs/shelf/README.md merge=headwater-regenerate\n",
    );
    root.write("store/readings.jsonl", "{\"a\":1}\n");
    root.write(
        "docs/shelf/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n# A shelf\n",
    );
    root.write(
        "engine/crates/census/fixtures/corpus.census",
        "docs/LICENSE\n  not a document\n",
    );

    let rendered = headwater_census::derived::population(root.path())
        .render(headwater_paint::ColorMode::Plain);
    for expected in [
        // Row 1: the path, its row, and the treatment that row takes.
        "store/readings.jsonl",
        "A line that depends on nothing",
        "merge=union",
        // Row 2: the path, its row, and what rebuilds it.
        "engine/crates/census/fixtures/corpus.census",
        "One record for each entity, in a fixed order",
        "HEADWATER_BLESS=1 cargo test",
        // Rows 3 and 4, which structure does not separate.
        "docs/shelf/README.md",
        "A fold over those records",
        "A fold over everything",
        "merge=headwater-regenerate",
        "headwater generate",
    ] {
        assert!(
            rendered.contains(expected),
            "the report does not name {expected:?}:\n{rendered}"
        );
    }
}

/// The row names are the evaluation table's words and not a paraphrase.
///
/// The evaluation is accepted and this verb cites it. A row renamed here and
/// not there leaves two vocabularies for one set of shapes.
#[test]
fn the_report_uses_the_words_of_the_evaluation_table() {
    let root = repository_root();
    let evaluation =
        std::fs::read_to_string(root.join("docs/evaluations/what-a-check-can-know.md"))
            .expect("the evaluation reads");
    for shape in headwater_census::derived::SHAPES {
        for row in shape.rows() {
            assert!(
                evaluation.contains(row),
                "`The shapes a record takes` no longer holds a row named \
                 {row:?}, so the report and the evaluation now use two \
                 vocabularies"
            );
        }
    }
}

/// A merge attribute this reader cannot expand is named rather than passed over.
///
/// `.gitattributes` is read as a list of paths. A pattern with a glob character
/// reaches files this reader cannot enumerate, and a declaration nothing reads
/// looks exactly like a declaration that agrees.
#[test]
fn a_merge_attribute_behind_a_glob_is_reported_rather_than_skipped() {
    let Some(root) = TempTree::outside("glob") else {
        return;
    };
    root.write(
        ".gitattributes",
        "# a comment naming merge=union, which is not a declaration\n\
         docs/**/*.md merge=headwater-regenerate\n\
         vendor/** whitespace=-trailing-space\n",
    );
    root.write("docs/shelf/README.md", "# hand written\n");

    let population = headwater_census::derived::population(root.path());
    assert_eq!(
        population.unreadable,
        vec!["docs/**/*.md".to_string()],
        "a merge attribute behind a glob was passed over, or a pattern with no \
         merge attribute was reported"
    );
    assert!(!population.agrees(), "the report claims the tree agrees");
    assert!(
        population
            .render(headwater_paint::ColorMode::Plain)
            .contains("docs/**/*.md"),
        "the report does not name the pattern it could not read:\n{}",
        population.render(headwater_paint::ColorMode::Plain)
    );
}

/// A path that two shape rules both match takes the shape of the first rule.
///
/// The contract reads the rules in a fixed order, and a producer output is a
/// fold before it is anything else. Each file below is written by a producer
/// and is also one complete record on every line. So the record-stream rule
/// also matches it, and read first it would call the fold `union`-safe. Swap
/// the fold and record-stream arms of `shape_of`, and this case fails.
///
/// A generated JSON projection on one line is the third such file, and
/// `a_generated_json_projection_on_one_line_is_a_fold` holds it.
#[test]
fn a_producer_output_whose_every_line_is_a_record_is_a_fold() {
    use headwater_census::derived::{Producer, Shape};

    let Some(root) = TempTree::outside("order") else {
        return;
    };
    root.write(".gitattributes", "");
    root.write(
        "engine/crates/a/fixtures/corpus.a",
        "{\"digest\":\"sha256:0a1b\"}\n{\"seen\":426}\n",
    );
    root.write(
        ".headwater/taxonomy.lock",
        "{\"digest\":\"sha256:0a1b\"}\n{\"packages\":2}\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    for (path, producer) in [
        ("engine/crates/a/fixtures/corpus.a", Producer::RecordedFold),
        (".headwater/taxonomy.lock", Producer::TaxonomyResolve),
    ] {
        assert!(
            population
                .outputs
                .iter()
                .any(|output| output.path == path && output.producer == producer),
            "{path} is not claimed by {producer:?}, so it cannot test the rule \
             order:\n{report}"
        );
        let member = population
            .members
            .iter()
            .find(|member| member.path == path)
            .unwrap_or_else(|| panic!("{path} is not in the report:\n{report}"));
        assert_eq!(
            member.shape,
            Shape::Fold,
            "{path} is a producer output and every line of it is a record; the \
             record-stream rule was read before the fold rule:\n{report}"
        );
    }
}

/// A marked file goes to the verb its marker names, and its shape stays the
/// shape of a generated file (#1415).
///
/// Both files below carry the generated-file marker. The export's marker says
/// that `headwater export` builds it at publish time, in the words
/// `headwater_mark::published_marker_text` writes, so `headwater generate` is
/// not its producer. Its shape is one record per entity, as a generated file's
/// is, and not a fold: a fold would ask `headwater init --git` for a `-merge`
/// line on a file that is never committed.
#[test]
fn a_marked_file_goes_to_the_verb_its_marker_names() {
    use headwater_census::derived::{Producer, Shape};

    let Some(root) = TempTree::outside("export") else {
        return;
    };
    root.write(".gitattributes", "");
    root.write(
        "exports/control.json",
        "{\n  \"headwater:generated\": \"graph_export. `headwater export` builds this file at \
         publish time, and no gate compares it. Edit the corpus, not this file.\",\n  \
         \"nodes\": []\n}\n",
    );
    root.write(
        "exports/filtered.json",
        "{\n  \"headwater:generated\": \"graph_export. `headwater generate` writes this file, \
         and `headwater generate --check` holds it. Edit the corpus, not this file.\",\n  \
         \"nodes\": []\n}\n",
    );

    // Generate's marker, and a value that quotes the published marker whole.
    // `claimed_by` reads the marker and not the file, so this stays generate's.
    root.write(
        "exports/quoting.json",
        "{\n  \"headwater:generated\": \"graph_export. `headwater generate` writes this file, \
         and `headwater generate --check` holds it. Edit the corpus, not this file.\",\n  \
         \"note\": \"graph_export. `headwater export` builds this file at publish time, and no \
         gate compares it. Edit the corpus, not this file.\",\n  \"nodes\": []\n}\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    for (path, producer) in [
        ("exports/control.json", Producer::Export),
        ("exports/filtered.json", Producer::Generate),
        ("exports/quoting.json", Producer::Generate),
    ] {
        let claimed: Vec<Producer> = population
            .outputs
            .iter()
            .filter(|output| output.path == path)
            .map(|output| output.producer)
            .collect();
        assert_eq!(claimed, vec![producer], "{path}:\n{report}");
        let member = population
            .members
            .iter()
            .find(|member| member.path == path)
            .unwrap_or_else(|| panic!("{path} is not in the report:\n{report}"));
        assert_eq!(member.shape, Shape::RecordPerEntity, "{path}:\n{report}");
        assert!(
            report.contains(&format!("{path} — rerun with `{}`", producer.command())),
            "{path} does not name `{}` as its rebuild:\n{report}",
            producer.command()
        );
    }
    assert!(
        population.undeclared.is_empty(),
        "a record-per-entity file needs no attribute:\n{report}"
    );
}

/// A tree that does not hold the engine workspace is not told to run the blessing.
///
/// The tree below is an adopter's: a recorded fixture whose opening states a
/// fold. In this repository it is the blessing run's. Here that producer is not
/// held, so it claims no file, and the report does not name its command. Make
/// the predicate always true and this case fails.
#[test]
fn a_tree_that_lacks_a_producer_is_not_told_to_run_it() {
    use headwater_census::derived::Producer;

    const FOLD: &str = "engine/crates/a/fixtures/corpus.a";
    let Some(root) = TempTree::outside_adopter("adopter") else {
        return;
    };
    root.write(".gitattributes", "");
    root.write(FOLD, "426 files\nsha256:0a1b\n");

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    let producer = Producer::RecordedFold;
    assert!(
        !producer.held_by(root.path()),
        "{producer:?} is held by a tree that does not carry the engine workspace"
    );
    assert!(
        !report.contains(producer.command()),
        "the report names `{}`, which this tree cannot run:\n{report}",
        producer.command()
    );
    assert!(
        population.outputs.is_empty(),
        "a producer the tree does not hold claimed a file:\n{report}"
    );
    assert!(
        !report.contains(FOLD),
        "the report names a file that no held producer writes:\n{report}"
    );
    assert!(
        // Three verbs: `generate`, `export` and `taxonomy resolve` (#1415).
        report.contains("computed from 3 producers"),
        "the opening count names the producers the tree holds:\n{report}"
    );
    assert!(
        population.agrees(),
        "an adopter tree with no attribute agrees:\n{report}"
    );

    // The same file, in a tree that holds the producer, is claimed.
    root.write(ENGINE_MANIFEST, "[workspace]\n");
    let population = headwater_census::derived::population(root.path());
    let claimed: Vec<&str> = population
        .outputs
        .iter()
        .map(|output| output.path.as_str())
        .collect();
    assert_eq!(claimed, vec![FOLD], "a held producer claims its file");
}

/// Inside a git repository, the merge attribute of every path is git's answer.
///
/// The verb once read the root `.gitattributes` alone, as a list of literal
/// paths. Git reads more than that: a `.gitattributes` in any directory, where
/// the deeper file wins; `$GIT_DIR/info/attributes`, which wins over all of
/// them; macros such as `binary`; a pattern with no slash, which matches at any
/// depth below its file; a glob; and a root file that opens with a byte order
/// mark. This tree plants each one, and each one gives git an answer the root
/// reader did not.
///
/// There is no table of expected layouts here. For every file of the tree the
/// case asks `git check-attr merge` and holds the verb's answer against it, so
/// the case passes only when the verb's answer is git's answer.
#[test]
fn derived_agrees_with_git_check_attr_on_every_path() {
    let root = TempTree::new("check-attr");
    root.git_init();
    plant_attribute_layouts(&root, true);

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    let attributes = headwater_census::derived::merge_attributes(root.path());

    let files = files_of(root.path());
    assert!(
        files.len() >= 10,
        "the planted tree is missing files: {files:#?}"
    );
    for path in &files {
        let git = git_treatment(root.path(), path);
        let verb = attributes
            .iter()
            .find(|(declared, _)| declared == path)
            .map(|(_, treatment)| *treatment)
            .unwrap_or(headwater_census::derived::Treatment::Unset);
        assert_eq!(
            verb, git,
            "the verb gives {path} {verb:?}, and `git check-attr merge` gives {git:?}:\n{report}"
        );
        if let Some(member) = population
            .members
            .iter()
            .find(|member| member.path == *path)
        {
            assert_eq!(
                member.treatment, git,
                "the report gives {path} {:?}, and `git check-attr merge` gives {git:?}:\n{report}",
                member.treatment
            );
        }
    }
    for fold in FOLDS {
        assert!(
            population.members.iter().any(|member| member.path == *fold),
            "{fold} is a producer output and is not in the report:\n{report}"
        );
    }
    assert!(
        population.unreadable.is_empty(),
        "git expands its own patterns, so no merge attribute is unreadable \
         inside a repository: {:#?}",
        population.unreadable
    );
}

/// Outside a git repository, the verb reads the root `.gitattributes` alone.
///
/// The same layouts as the case above, with no `git init`. No git answer
/// exists here, so the root file gives every treatment. A nested file is not
/// read, and it is named as unreadable with the glob in the root file, so the
/// verb exits 1 rather than report agreement for a layout it did not read.
#[test]
fn outside_a_git_repository_the_root_gitattributes_alone_is_read() {
    use headwater_census::derived::Treatment;

    let Some(root) = TempTree::outside("no-repository") else {
        return;
    };
    plant_attribute_layouts(&root, false);

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    let treatment_of = |path: &str| {
        population
            .members
            .iter()
            .find(|member| member.path == path)
            .unwrap_or_else(|| panic!("{path} is not in the report:\n{report}"))
            .treatment
    };
    for (path, expected) in [
        // The root declares it, and the nested `-merge` is not read.
        ("sub/out.md", Treatment::Regenerate),
        // Only a nested file declares it.
        ("other/gen.md", Treatment::Unset),
        // The root declares it, and the nested `binary` is not read.
        ("m/README.md", Treatment::Regenerate),
    ] {
        assert_eq!(
            treatment_of(path),
            expected,
            "outside a repository {path} did not take the root file's answer:\n{report}"
        );
    }
    assert_eq!(
        population.unreadable,
        [
            "c/.gitattributes",
            "glob/*.md",
            "m/.gitattributes",
            "other/.gitattributes",
            "sub/.gitattributes",
        ]
        .map(String::from)
        .to_vec(),
        "the root reader did not name the glob it cannot expand and every \
         nested file it does not read:\n{report}"
    );
    assert!(!population.agrees(), "the report claims the tree agrees");
    assert!(
        report.contains(
            "these `.gitattributes` files are below the root, and this reader \
             does not read them, so no shape of this tree was held against them:\n    \
             c/.gitattributes\n    m/.gitattributes\n    other/.gitattributes\n    \
             sub/.gitattributes\n"
        ),
        "the report does not name the nested files under their own heading:\n{report}"
    );
    assert!(
        report.contains(
            "these carry a merge attribute behind a pattern this reader cannot \
             expand, so no shape of this tree was held against them:\n    glob/*.md\n"
        ),
        "the report does not name the glob under its own heading:\n{report}"
    );
}

/// Outside a git repository, a nested `.gitattributes` is named whatever its directory is called.
///
/// A walk path is a file name and not a pattern. A directory name that holds
/// `[`, `]`, `*` or `?` is legal, and a filter that reads such a path as a glob
/// drops its `.gitattributes` from the report, so the verb states agreement
/// for a file it did not read.
///
/// Windows refuses `?` and `*` in a file name, so on Windows the case plants
/// the `[1]` directory alone.
#[test]
fn outside_a_git_repository_a_nested_file_under_a_glob_character_is_named() {
    let Some(root) = TempTree::outside("glob-named-directories") else {
        return;
    };
    let planted: Vec<String> = [
        "br[1]/.gitattributes",
        "q?/x/.gitattributes",
        "star*/.gitattributes",
    ]
    .into_iter()
    .filter(|path| cfg!(unix) || !path.contains(['?', '*']))
    .map(String::from)
    .collect();
    for path in &planted {
        root.write(path, "gen.md merge=headwater-regenerate\n");
    }

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert_eq!(
        population.unreadable, planted,
        "a nested file under a directory with a glob character was dropped:\n{report}"
    );
    assert!(!population.agrees(), "the report claims the tree agrees");
    assert!(
        report.contains("no merge attribute is behind a pattern this verb cannot expand\n"),
        "a nested file was reported as a root pattern:\n{report}"
    );
}

/// Outside a git repository, a leading `/` of a root line is an anchor.
///
/// The companion of `a_root_declaration_with_a_leading_slash_is_asked_of_git_without_it`.
/// The `/` anchors the pattern to the root and is not part of the path, so
/// `/gen.md` declares the produced `gen.md`. Read with the `/`, the report
/// shows `gen.md` undeclared and `/gen.md` unproduced.
#[test]
fn outside_a_git_repository_a_leading_slash_of_a_root_line_is_not_part_of_the_path() {
    let Some(root) = TempTree::outside("leading-slash-no-repository") else {
        return;
    };
    root.write(".gitattributes", "/gen.md merge=headwater-regenerate\n");
    root.write(
        "gen.md",
        "<!-- headwater:generated shelf_index. -->\n\n# 48 decisions\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        population.undeclared.is_empty(),
        "the produced path was not read as declared:\n{report}"
    );
    assert!(
        population.unproduced.is_empty(),
        "the anchor was read as part of the path:\n{report}"
    );
}

/// A merge attribute behind a glob is expanded by git inside a repository.
///
/// The companion of `a_merge_attribute_behind_a_glob_is_reported_rather_than_skipped`,
/// which holds the same tree with no repository.
#[test]
fn a_merge_attribute_behind_a_glob_is_expanded_by_git_inside_a_repository() {
    let root = TempTree::new("glob-git");
    root.git_init();
    root.write(
        ".gitattributes",
        "docs/**/*.md merge=headwater-regenerate\n\
         vendor/** whitespace=-trailing-space\n",
    );
    root.write("docs/shelf/README.md", "# hand written\n");

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        population.unreadable.is_empty(),
        "git expands the glob, so nothing is unreadable:\n{report}"
    );
    assert_eq!(
        population.unproduced,
        vec!["docs/shelf/README.md".to_string()],
        "the glob reaches a hand-written file, and the report did not say so:\n{report}"
    );
}

/// A fold that the committed file declares `-merge` agrees, in a clone with no override.
///
/// This is the tree CI checks out and the tree an unconfigured clone holds
/// ([#1058](https://github.com/headwater-ai/headwater/issues/1058)): the
/// committed `.gitattributes` unsets the merge of each fold, so a merge keeps
/// the current side and records a conflict, and only a clone that ran
/// `headwater init --git --git-config` overrides it with the driver in
/// `$GIT_DIR/info/attributes`. Both answers agree for a fold. The second arm
/// is what makes the first one a measurement: the same fold with no attribute
/// is still reported.
#[test]
fn a_fold_declared_unset_in_the_committed_file_agrees_with_or_without_the_override() {
    use headwater_census::derived::Treatment;
    let fold = "<!-- headwater:generated shelf_index. -->\n\n48 decisions\n";

    let root = TempTree::new("unset-fold");
    root.git_init();
    root.write(".gitattributes", "k/README.md -merge\n");
    root.write("k/README.md", fold);
    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    let member = population
        .members
        .iter()
        .find(|member| member.path == "k/README.md")
        .unwrap_or_else(|| panic!("k/README.md is not in the report:\n{report}"));
    assert_eq!(member.treatment, Treatment::Refuse, "{report}");
    assert!(
        population.agrees(),
        "a `-merge` fold with no override agrees:\n{report}"
    );
    assert_eq!(
        headwater_census::derived::declared_paths(root.path()),
        vec!["k/README.md".to_string()],
        "a `-merge` line is a declaration, so `init --git` appends no second one"
    );

    root.write(
        ".git/info/attributes",
        "k/README.md merge=headwater-regenerate\n",
    );
    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        population.agrees(),
        "a fold under the override agrees:\n{report}"
    );

    let bare = TempTree::new("unattributed-fold");
    bare.git_init();
    bare.write("k/README.md", fold);
    let population = headwater_census::derived::population(bare.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        !population.agrees(),
        "a fold with no attribute is reported:\n{report}"
    );
}

/// A literal `-merge` line on a path no producer writes is reported, and `binary` is not.
///
/// The reverse direction of the declaration. A `-merge` left behind on a file
/// that a person now edits keeps one side of every merge of it, which is the
/// worse failure `.gitattributes` names. `*.png binary` and a `binary` line
/// are how a repository marks a file a person made, so neither is held.
#[test]
fn a_stale_unset_line_is_reported_and_a_binary_one_is_not() {
    let root = TempTree::new("stale-unset");
    root.git_init();
    root.write(
        ".gitattributes",
        "docs/handbook.md -merge\nlogo.png binary\n*.jpg binary\n",
    );
    root.write("docs/handbook.md", "# A handbook a person edits\n");
    root.write("logo.png", "not really a picture\n");
    root.write("photo.jpg", "not really a picture\n");
    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert_eq!(
        population.unproduced,
        vec!["docs/handbook.md".to_string()],
        "{report}"
    );
}

/// A merge driver that the verb does not know is named in the report.
///
/// `merge=ours` is not a treatment that a shape takes. A fold under it is a
/// disagreement, and the driver name is printed rather than read as no
/// attribute.
#[test]
fn a_merge_driver_the_verb_does_not_know_is_named() {
    use headwater_census::derived::Treatment;

    let root = TempTree::new("unknown-driver");
    root.git_init();
    root.write(".gitattributes", "k/README.md merge=ours\n");
    root.write(
        "k/README.md",
        "<!-- headwater:generated shelf_index. -->\n\n48 decisions\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    let member = population
        .members
        .iter()
        .find(|member| member.path == "k/README.md")
        .unwrap_or_else(|| panic!("k/README.md is not in the report:\n{report}"));
    assert_eq!(member.treatment, Treatment::Unknown, "{report}");
    assert!(member.disagreement().is_some(), "{report}");
    assert_eq!(
        population.drivers,
        vec![("k/README.md".to_string(), "ours".to_string())],
        "{report}"
    );
    assert!(report.contains("k/README.md merge=ours"), "{report}");
    assert!(!population.agrees(), "{report}");
}

/// Inside a repository, a declared path with no file still reaches git.
///
/// Git answers only for the paths it is asked about, and the walk asks only
/// about files on disk. So the verb also asks about every literal path of the
/// root `.gitattributes`, and about the lock. Without the first, a
/// declaration whose file is gone drops out of the `unproduced` direction.
/// Without the second, a nested file that declares the lock before
/// `headwater taxonomy resolve` has written it is not seen, and
/// `headwater init --git` appends a second declaration.
#[test]
fn a_declared_path_with_no_file_is_asked_of_git_inside_a_repository() {
    let root = TempTree::new("absent");
    root.git_init();
    root.write(
        ".gitattributes",
        "docs/gone.md merge=headwater-regenerate\n",
    );
    root.write(
        ".headwater/.gitattributes",
        "taxonomy.lock merge=headwater-regenerate\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        population.unproduced.contains(&"docs/gone.md".to_string()),
        "a root declaration whose file is gone was not reported:\n{report}"
    );
    assert!(
        !population.agrees(),
        "the report claims the tree agrees:\n{report}"
    );
    assert!(
        headwater_census::derived::declared_paths(root.path())
            .contains(&headwater_census::derived::LOCK.to_string()),
        "a nested declaration of the lock, before the lock exists, was not read:\n{report}"
    );
}

/// A root declaration that begins with `/` is asked of git without the `/`.
///
/// The `/` anchors a pattern to the root, and git refuses the whole
/// `check-attr` run for a path that begins with one. Asked with it, git's
/// answer for every path of the tree is lost, and the nested declaration of
/// `sub/notes.md` below drops out of the report.
#[test]
fn a_root_declaration_with_a_leading_slash_is_asked_of_git_without_it() {
    let root = TempTree::new("leading-slash");
    root.git_init();
    root.write(".gitattributes", "/gone.md merge=headwater-regenerate\n");
    root.write(
        "sub/.gitattributes",
        "notes.md merge=headwater-regenerate\n",
    );
    root.write("sub/notes.md", "# hand written\n");

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert_eq!(
        population.refused, None,
        "git refused the question:\n{report}"
    );
    assert_eq!(
        population.unproduced,
        vec!["gone.md".to_string(), "sub/notes.md".to_string()],
        "a declared path with no producer was not reported:\n{report}"
    );
}

/// A root declaration of a path outside the tree does not cost git's answer.
///
/// Git refuses the whole `check-attr` run for `../escape.md`, and no pattern
/// that names it can match a file of the tree. So the verb does not ask about
/// it, and the nested declaration of the lock is still read.
#[test]
fn a_root_declaration_outside_the_tree_does_not_discard_git_s_answer() {
    let root = TempTree::new("escape");
    root.git_init();
    root.write(
        ".gitattributes",
        "../escape.md merge=headwater-regenerate\n",
    );
    root.write(
        ".headwater/.gitattributes",
        "taxonomy.lock merge=headwater-regenerate\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert_eq!(
        population.refused, None,
        "git refused the question:\n{report}"
    );
    assert!(
        headwater_census::derived::declared_paths(root.path())
            .contains(&headwater_census::derived::LOCK.to_string()),
        "the nested declaration of the lock was lost:\n{report}"
    );
}

/// A generated JSON projection written on one line is a fold, never a record stream.
///
/// The marker is the first member of an object that `{` opens on the same
/// line, so the file is one line and that line is one record. Before #809 the
/// marker rule read the key only at the start of a line, nobody claimed the
/// file, and the record-stream rule reported it as a line that depends on
/// nothing and told the reader to put `merge=union` on it. `union` on a fold
/// keeps both sides of the one line, which is true of neither branch. Read the
/// marker only at the start of a line again, or read the record-stream rule
/// before the producer rule, and this case fails.
#[test]
fn a_generated_json_projection_on_one_line_is_a_fold() {
    use headwater_census::derived::{Producer, Shape};

    let root = TempTree::adopter("compact");
    root.git_init();
    let path = "out/compact.json";
    root.write(
        path,
        "{\"headwater:generated\": \"projection. Do not edit.\", \"count\": 3, \"items\": [\"a\",\"b\",\"c\"]}\n",
    );

    let population = headwater_census::derived::population(root.path());
    let report = population.render(headwater_paint::ColorMode::Plain);
    assert!(
        population
            .outputs
            .iter()
            .any(|output| output.path == path && output.producer == Producer::Generate),
        "{path} is not claimed by `headwater generate`:\n{report}"
    );
    let member = population
        .members
        .iter()
        .find(|member| member.path == path)
        .unwrap_or_else(|| panic!("{path} is not in the report:\n{report}"));
    assert_eq!(
        member.shape,
        Shape::Fold,
        "{path} is a projection on one line, and a projection is a fold:\n{report}"
    );
    assert!(
        !report
            .lines()
            .any(|line| line.contains(path) && line.contains("depends on nothing")),
        "{path} is reported as a line that depends on nothing:\n{report}"
    );
}

/// The producer outputs `plant_attribute_layouts` writes.
const FOLDS: &[&str] = &[
    "top.md",
    "sub/out.md",
    "other/gen.md",
    "m/README.md",
    "c/d/README.md",
    "i/README.md",
    "glob/a.md",
    "plain/README.md",
];

/// Every layout by which git gives a path a merge attribute that the root file does not state.
///
/// Every file except the `.gitattributes` files and the store is a producer
/// output, so each one is a member of the report and carries a treatment.
fn plant_attribute_layouts(root: &TempTree, repository: bool) {
    let fold = "<!-- headwater:generated shelf_index. -->\n\n48 decisions\n";
    root.write(
        ".gitattributes",
        "\u{feff}top.md merge=headwater-regenerate\n\
         sub/out.md merge=headwater-regenerate\n\
         m/README.md merge=headwater-regenerate\n\
         c/d/README.md merge=headwater-regenerate\n\
         i/README.md merge=headwater-regenerate\n\
         glob/*.md merge=headwater-regenerate\n\
         plain/README.md merge=headwater-regenerate\n\
         store/readings.jsonl merge=union\n",
    );
    // A nested file unsets the root's driver.
    root.write("sub/.gitattributes", "out.md -merge\n");
    // A nested file declares a producer output that the root does not name.
    root.write(
        "other/.gitattributes",
        "gen.md merge=headwater-regenerate\n",
    );
    // The `binary` macro expands to `-merge`.
    root.write("m/.gitattributes", "README.md binary\n");
    // A pattern with no slash matches at any depth below its file.
    root.write("c/.gitattributes", "README.md merge=union\n");
    if repository {
        // `$GIT_DIR/info/attributes` wins over every `.gitattributes`.
        root.write(".git/info/attributes", "i/README.md merge=union\n");
    }
    for path in FOLDS {
        root.write(path, fold);
    }
    root.write("store/readings.jsonl", "{\"a\":1}\n");
}

/// Every file of a tree except git's own state, relative to its root.
fn files_of(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a directory").flatten() {
            let path = entry.path();
            if entry.file_name() == ".git" {
                continue;
            }
            if path.is_dir() {
                walk(&path, root, found);
            } else {
                let relative = path.strip_prefix(root).expect("under the root");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut found = Vec::new();
    walk(root, root, &mut found);
    found.sort();
    found
}

/// The treatment `git check-attr merge` gives a path, asked of git directly.
fn git_treatment(root: &Path, path: &str) -> headwater_census::derived::Treatment {
    use headwater_census::derived::Treatment;
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["check-attr", "merge", "--", path])
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git check-attr failed on {path}");
    let text = String::from_utf8_lossy(&output.stdout);
    let value = text
        .trim_end()
        .rsplit(": ")
        .next()
        .expect("git prints a value");
    match value {
        "union" => Treatment::Union,
        "headwater-regenerate" => Treatment::Regenerate,
        "unset" | "binary" => Treatment::Refuse,
        "unspecified" | "set" | "text" => Treatment::Unset,
        other => panic!("this tree plants no merge driver named {other}"),
    }
}

/// The file whose presence means a tree holds the blessing run.
const ENGINE_MANIFEST: &str = "engine/Cargo.toml";

/// A tree under a directory this process owns, removed when the case ends.
///
/// Keyed on the process identifier and a label, because `cargo` runs the cases
/// of one target as threads of one process and a helper keyed on the pid alone
/// races with its siblings.
struct TempTree(PathBuf);

impl TempTree {
    /// A tree that holds all three producers, as this repository does.
    ///
    /// The engine workspace is planted, because a tree that lacks it is not
    /// asked about the blessing run at all.
    fn new(label: &str) -> TempTree {
        let tree = TempTree::adopter(label);
        tree.write(ENGINE_MANIFEST, "[workspace]\n");
        tree
    }

    /// A tree that holds only the two verb producers, as an adopter's does.
    ///
    /// It sits under the directory [`outside_base`] finds where there is one,
    /// so what a repository above it declares or ignores does not reach a
    /// case that runs `git init` in it either (#1192).
    fn adopter(label: &str) -> TempTree {
        let base = clean_base(&base_candidates()).unwrap_or_else(|_| std::env::temp_dir());
        TempTree::made(base.join(format!("headwater-derived-{}-{label}", std::process::id())))
    }

    /// A tree as [`TempTree::new`] makes it, under a directory with no `.git`
    /// entry above it, for a case that reads the tree with no git answer. A
    /// case that never runs `git init` is one: a repository above it would
    /// answer for it, with whatever that repository declares and ignores.
    /// `None` when no such directory is found, and the case then returns
    /// with the reason on standard error.
    fn outside(label: &str) -> Option<TempTree> {
        let tree = TempTree::outside_adopter(label)?;
        tree.write(ENGINE_MANIFEST, "[workspace]\n");
        Some(tree)
    }

    /// A tree as [`TempTree::adopter`] makes it, under the same terms as
    /// [`TempTree::outside`].
    fn outside_adopter(label: &str) -> Option<TempTree> {
        Some(TempTree::made(outside_base()?.join(format!(
            "headwater-derived-{}-{label}",
            std::process::id()
        ))))
    }

    fn made(path: PathBuf) -> TempTree {
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a temporary tree");
        TempTree(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn write(&self, relative: &str, text: &str) {
        let at = self.0.join(relative);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("a directory");
        std::fs::write(&at, text).expect("a file");
    }

    /// Turn this tree into a git repository, so `headwater_vcs::ignored` —
    /// which `population` calls — reads back a `.gitignore` this tree wrote.
    /// Git needs a repository to resolve an ignore rule at all: a
    /// `.gitignore` beside no `.git` binds nothing, the same fact
    /// `headwater-vcs`'s own `a_tree_with_no_git_repository_reports_nothing_ignored`
    /// covers from the other side.
    fn git_init(&self) {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(["init", "-q"])
            .status()
            .expect("git runs");
        assert!(status.success(), "git init failed in {}", self.0.display());
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A directory for a tree outside every git repository, or `None`, with one
/// line on standard error, when no candidate is one.
///
/// `std::env::temp_dir()` follows `TMPDIR`, and a `TMPDIR` inside a git work
/// tree puts that work tree above every scratch tree, so git finds it and
/// `population` reads git's answer rather than the root file's (#1192).
/// `population` runs in this process, so no per-command environment reaches
/// it, and a case does not change the environment of a process that cargo
/// shares between the cases of one target.
fn outside_base() -> Option<PathBuf> {
    clean_base(&base_candidates())
        .map_err(|refused| eprintln!("skipped, no scratch base outside git: {refused}"))
        .ok()
}

/// `std::env::temp_dir()`, then on unix the three directories a host keeps
/// for scratch files, in the order [`outside_base`] tries them.
fn base_candidates() -> Vec<PathBuf> {
    let mut candidates = vec![std::env::temp_dir()];
    if cfg!(unix) {
        candidates.extend(["/tmp", "/var/tmp", "/dev/shm"].map(PathBuf::from));
    }
    candidates
}

/// The first of `candidates` that is a directory with no `.git` entry in it
/// or in any directory above it, canonical, or every refusal in one line.
fn clean_base(candidates: &[PathBuf]) -> Result<PathBuf, String> {
    let mut refused = Vec::new();
    for candidate in candidates {
        let at = match candidate.canonicalize() {
            Ok(at) if at.is_dir() => at,
            Ok(_) => {
                refused.push(format!("{} is not a directory", candidate.display()));
                continue;
            }
            Err(error) => {
                refused.push(format!("{}: {error}", candidate.display()));
                continue;
            }
        };
        match at
            .ancestors()
            .map(|dir| dir.join(".git"))
            .find(|git| git.exists())
        {
            Some(git) => refused.push(format!(
                "{} is below {}",
                candidate.display(),
                git.display()
            )),
            None => return Ok(at),
        }
    }
    Err(refused.join("; "))
}

/// The scratch base is the first candidate with no `.git` entry above it.
///
/// A candidate below a directory that holds `.git` is passed over and named,
/// and the clean candidate after it is taken. Test only the candidate itself,
/// or take the first candidate unread, and this case fails (#1192).
#[test]
fn the_scratch_base_passes_over_a_candidate_inside_a_git_work_tree() {
    let Some(clean) = outside_base() else {
        return;
    };
    let outer = TempTree(clean.join(format!(
        "headwater-derived-{}-base-selection",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(outer.path());
    std::fs::create_dir_all(outer.path().join(".git")).expect("a directory");
    std::fs::create_dir_all(outer.path().join("tmp")).expect("a directory");
    let inside = outer.path().join("tmp");

    let refused = clean_base(std::slice::from_ref(&inside))
        .expect_err("a candidate inside a work tree is no base");
    assert!(
        refused.contains(&outer.path().join(".git").display().to_string()),
        "the refusal names the `.git` entry above the candidate: {refused}"
    );
    assert_eq!(
        clean_base(&[inside, clean.clone()]),
        Ok(clean),
        "the clean candidate after it is taken"
    );

    // A candidate that is a link into a work tree is inside it. Read the
    // ancestors of the link rather than of its target, and this fails.
    #[cfg(unix)]
    {
        let link = TempTree(outer.path().with_extension("link"));
        let _ = std::fs::remove_file(&link.0);
        std::os::unix::fs::symlink(outer.path().join("tmp"), &link.0).expect("the link is made");
        assert!(
            clean_base(std::slice::from_ref(&link.0)).is_err(),
            "a link into a work tree is no base"
        );
    }

    // A candidate that holds `.git` itself is the top of a work tree. Read
    // only the directories above a candidate, and this fails.
    assert!(
        clean_base(std::slice::from_ref(&outer.0)).is_err(),
        "a candidate that holds `.git` is no base"
    );

    // A gitfile names a repository as a `.git` directory does, and a
    // worktree of a repository has one. Read only a directory, and this fails.
    std::fs::remove_dir_all(outer.path().join(".git")).expect("the directory goes");
    std::fs::write(outer.path().join(".git"), "gitdir: /elsewhere\n").expect("the gitfile writes");
    assert!(
        clean_base(&[outer.path().join("tmp")]).is_err(),
        "a candidate below a gitfile is no base"
    );
}
