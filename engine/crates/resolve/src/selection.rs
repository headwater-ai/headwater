// SPDX-License-Identifier: Apache-2.0
//! Which bundle a consumer left out, derived rather than declared.
//!
//! A bundle selection that omits a bundle another selected bundle reads is
//! refused by [`crate::rules`], once for every name the omission left dangling.
//! The refusal is correct and it names the wrong thing: it names the seven
//! addresses that read a missing name, and never the one bundle that declares
//! all seven. A reader who does not already know the package cannot get from
//! one to the other.
//!
//! A selection can also leave nothing dangling and still be refused, because a
//! bundle it selected declares a purpose that only a kind of an unselected
//! bundle serves. `[evidence-and-obligation, requirement-verification]` is
//! refused this way for `purposes.obligation` (#2381). The refusal names the
//! purpose, and the reader needs the bundle whose kind serves it. This module
//! answers both refusals, the dangling names first and alone: the bundle that
//! supplies a missing name often changes which purposes are served, so advice
//! about purposes is true only of a selection that leaves no name dangling.
//!
//! # Why this derives the answer instead of reading a label
//!
//! A bundle may declare `requires:`, and
//! [HW-DR-0040](../../../../docs/decisions/0040-q40-whether-extends-bundle-requires-and-an-overlay-s-taxonomy-key-are-a-mechanism-or-a-label.md)
//! ruled that key a label, and it never adds a bundle to a selection.
//! [Q67](../../../../docs/decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md)
//! later gave it one reader, [`crate::order`], which orders a selection and lets
//! a bundle write into the bundles it names. Neither ruling makes the key a list
//! of what a selection lacks, and this module does not read it. Three
//! measurements are why the label is not the answer here anyway.
//!
//! 1. **The label is optional, and most publishers leave it empty.** Six of the
//!    nine bundles this repository's own package ships declare `requires: []`:
//!    `brd-prd`, `diataxis`, `diataxis-site`, `evidence-and-obligation`,
//!    `operations` and `standards-spec`. Only `design-spec`, `decision-record` and
//!    `requirement-verification` name anything. A derivation works
//!    on a third-party package whose author never wrote the key.
//! 2. **The label is unread, so no rule reports one that is wrong.** The three
//!    values here are correct because a person keeps them so, with the reason
//!    written at the point of each change: HW-DR-0044 moved `decision-record`
//!    from `design-spec` to `evidence-and-obligation`, and the comment above the
//!    key names the two addresses that moved. That is care rather than a
//!    mechanism, and care does not reach a package this engine did not write.
//! 3. **A derivation cannot disagree with the refusal it explains**, because it
//!    is the same traversal. [`crate::rules::dangling`] produces the names, and
//!    the same function run over a candidate's resolution says which of them the
//!    candidate declares. There is no second reading of "what does this bundle
//!    declare" to drift against the first. [`crate::rules::unserved`] does the
//!    same for the purposes, so a kind that serves a purpose through `is_a` is
//!    counted where a raw read of a bundle's `kinds` would miss it.
//!
//! # What it costs, and where
//!
//! One resolution per bundle the package ships that the consumer did not select,
//! and only on a path that has already failed. A selection that resolves reaches
//! none of this.

use crate::package::{self, Consumer};
use headwater_yaml::Mapping;
use std::collections::BTreeSet;
use std::path::Path;

/// The declaration a bundle selection is written in.
///
/// One incomplete selection, two readers. A corpus writes its selection in
/// `.headwater/taxonomy.yml` and meets the refusal at `taxonomy resolve`; a
/// publisher writes one in an assembly recipe and meets it at `taxonomy
/// publish`. The names to add are the same names and the sentence that names
/// them is the same sentence. What differs is the file the reader opens and the
/// key inside it, and telling a publisher to edit a consumer declaration they do
/// not have is advice nobody can take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    /// A corpus's own `bundles:`, read by `taxonomy resolve` and `taxonomy
    /// validate`.
    Corpus,
    /// An assembly recipe's `from.bundles:`, read by `taxonomy publish
    /// --assembly`, at the path the publisher edits.
    Recipe(String),
}

impl Selection {
    /// Who made the selection, as the message's subject.
    fn selector(&self) -> &'static str {
        match self {
            Selection::Corpus => "this repository",
            Selection::Recipe(_) => "this recipe",
        }
    }

    /// The key and the file a reader adds a bundle to.
    fn add_to(&self) -> String {
        match self {
            Selection::Corpus => format!("`bundles:` in {}", package::CONSUMER),
            Selection::Recipe(at) => format!("`from.bundles:` in {at}"),
        }
    }
}

/// What the refusal under the advice reported as missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// Names that the selection reads and nothing declares, which the
    /// referential-integrity refusal reports.
    Names,
    /// Purposes that the selection declares and no concrete kind serves, which
    /// the purpose-completeness refusal reports. Advice of this kind is given
    /// only where no name dangles.
    Purposes,
}

/// One bundle, and the dangling names it would supply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supplies {
    /// The bundle's name, as `bundles:` would carry it.
    pub bundle: String,
    /// The names the refusal reported that this bundle declares, or under
    /// [`Missing::Purposes`] the purposes a kind of this bundle serves, in the
    /// order the refusal reported them, deduplicated.
    pub names: Vec<String>,
}

/// What a consumer could add to complete an incomplete selection.
///
/// It is never empty: [`advice`] returns `None` rather than an `Advice` naming
/// nothing. A message that always names something is a message that will
/// eventually name the wrong thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Advice {
    /// The package the bundles belong to, as the consumer pinned it.
    pub package: String,
    /// Which refusal this advice answers, which decides what
    /// [`Advice::dangling`] counts and the words the message uses.
    pub missing: Missing,
    /// How many names the selection left dangling, or under
    /// [`Missing::Purposes`] how many purposes it left unserved, which is the
    /// denominator every count in the message is over.
    pub dangling: usize,
    /// How many of them any of these bundles declares, which is never more than
    /// [`Advice::dangling`] and is often less. The message says both numbers,
    /// because "add this" over a bundle that supplies four of seven is the
    /// wrong-bundle failure in slow motion.
    pub supplied: usize,
    /// Each unselected bundle that declares at least one of them, in the order
    /// the package ships them.
    pub bundles: Vec<Supplies>,
    /// Where the selection is written, which decides what the last line tells
    /// the reader to edit.
    pub selection: Selection,
    /// The bundles the selection names, as written, so that the message can
    /// show the line with one bundle added.
    pub selected: Vec<String>,
}

impl Advice {
    /// The lines a verb prints under the refusal.
    ///
    /// Every bundle is named with what it supplies, and no bundle is presented
    /// as sufficient unless its own count says so. A reader who cannot see
    /// which names are still unaccounted for after adding one bundle is a
    /// reader who runs the same refusal twice.
    pub fn render(&self) -> String {
        match self.missing {
            Missing::Names => self.render_names(),
            Missing::Purposes => self.render_purposes(),
        }
    }

    /// The message under a purpose-completeness refusal.
    ///
    /// The first sentence differs from the one under a dangling name, because
    /// "names that nothing declares" is false here: every name is declared, and
    /// what is missing is a kind. Where one bundle serves every unserved
    /// purpose, the message shows the selection line with that bundle added, so
    /// the reader copies one line rather than composing it.
    fn render_purposes(&self) -> String {
        let total = self.dangling;
        let supplied = self.supplied;
        let named = if total == 1 {
            "one purpose".to_string()
        } else {
            format!("{total} purposes")
        };
        let (subject, stated) = if self.bundles.len() == 1 {
            ("A bundle", "serves")
        } else {
            ("Bundles", "serve")
        };
        let mut out = format!(
            "this bundle selection is incomplete. No kind serves {named} that the findings \
             above name. {subject} `{}` ships that {} did not select {stated} {supplied} of \
             them:\n",
            self.package,
            self.selection.selector()
        );
        for supplies in &self.bundles {
            let names: Vec<String> = supplies
                .names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect();
            out.push_str(&format!(
                "  `{}` serves {} of the {total}: {}\n",
                supplies.bundle,
                supplies.names.len(),
                names.join(", ")
            ));
        }
        let enough: Vec<&Supplies> = self
            .bundles
            .iter()
            .filter(|supplies| supplies.names.len() == total)
            .collect();
        let Some(first) = enough.first() else {
            out.push_str(&format!(
                "Add what you need to {}\n",
                self.selection.add_to()
            ));
            return out;
        };
        let lead = if self.bundles.len() == 1 {
            String::new()
        } else if enough.len() == self.bundles.len() {
            "One of these is enough. ".to_string()
        } else {
            format!("`{}` alone is enough. ", first.bundle)
        };
        let mut line = self.selected.clone();
        line.push(first.bundle.clone());
        out.push_str(&format!(
            "{lead}Add it to {}, for example:\n  bundles: [{}]\n",
            self.selection.add_to(),
            line.join(", ")
        ));
        out
    }

    /// The message under a referential-integrity refusal.
    fn render_names(&self) -> String {
        let total = self.dangling;
        let supplied = self.supplied;
        // The findings and the names are two counts over two populations: seven
        // addresses can read four names. A message that says "4 of the 4 names
        // above" over seven printed lines asks the reader to reconcile them, so
        // this states the second population before it counts anything.
        let named = if total == 1 {
            "one name".to_string()
        } else {
            format!("{total} names")
        };
        let (subject, stated) = if self.bundles.len() == 1 {
            ("A bundle", "declares")
        } else {
            ("Bundles", "declare")
        };
        let mut out = format!(
            "this bundle selection is incomplete. The findings above read {named} that nothing \
             declares. {subject} `{}` ships that {} did not select {stated} {supplied} of \
             them:\n",
            self.package,
            self.selection.selector()
        );
        for supplies in &self.bundles {
            let names: Vec<String> = supplies
                .names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect();
            out.push_str(&format!(
                "  `{}` declares {} of the {total}: {}\n",
                supplies.bundle,
                supplies.names.len(),
                names.join(", ")
            ));
        }
        out.push_str(&format!(
            "Add what you need to {}\n",
            self.selection.add_to()
        ));
        out
    }
}

/// Which bundle the consumer left out, or nothing.
///
/// `None` where the selection resolves, where it fails for a reason that is not
/// a dangling name or an unserved purpose, where the package ships no
/// unselected bundle, and where no unselected bundle declares any of the
/// dangling names or serves any of the unserved purposes. The last of those is
/// the case the message exists to stay quiet about: a purpose only the
/// consumer's own overlay declares is one no bundle can serve.
///
/// A candidate is resolved where `package::selected` would put it, before the
/// overlay, and with the overlay in place. So a bundle whose serving kind the
/// overlay removes is not named, because adding it would not serve the purpose.
///
/// # What this does not measure, and what a reader meets because of it
///
/// A candidate is judged on the names it **supplies** out of the current
/// dangling set, and never on the names it **introduces**. So a bundle that
/// declares the one name the reader is missing, and whose own declarations read
/// a second name nothing declares, is reported as supplying 1 of the 1.
///
/// The reader adds it, runs again, and takes a fresh refusal on the new name
/// with no advice under it, because nothing in the library supplies that one.
/// **A reader is sent round twice and the second round is silent.** The counts
/// are true at each step and the sequence is still worse than one refusal.
///
/// Nothing in `headwater/standard` reaches this: `evidence-and-obligation`
/// supplies all four of the names the incomplete triple leaves dangling and
/// introduces none. A third-party library can. Reporting what a candidate
/// introduces means a second traversal per candidate and a message that carries
/// two lists, and it is not built here.
pub fn advice(root: &Path, consumer: &Consumer) -> Option<Advice> {
    let (directory, manifest) = package::located(root, &consumer.package)?;
    derive(
        root,
        &directory,
        &manifest,
        consumer,
        Selection::Corpus,
        &|trial| taxonomy(root, trial),
    )
}

/// The same advice for a publisher whose selection is an assembly recipe.
///
/// [#582](https://github.com/headwater-ai/headwater/issues/582) put a
/// referential-integrity refusal on the publish path, and this is what a
/// publisher who meets it reads under it. It is the recipe half of
/// [#579](https://github.com/headwater-ai/headwater/issues/579): the refusal
/// names the addresses that read a missing name, and this names the bundle that
/// declares them and the key to add it to.
///
/// It is one entry point rather than two, because the recipe is where every
/// input comes from: `assembly::read` holds the recipe to the package that
/// carries it, and `recipe.from` is already the shape of a [`Consumer`]. A
/// caller that had to build that pairing itself would be a second answer to
/// "what did this recipe select".
///
/// `None` for every reason [`advice`] returns `None`, and additionally where the
/// recipe does not read at all. A caller reaching this is already reporting a
/// refusal, so a second refusal here is noise: it prints nothing rather than
/// saying that the thing the reader is already being refused for could not be
/// read a second time.
///
/// # What it does not see
///
/// The trial resolves the recipe's selection with no overlay, so a hub layer
/// (`overlay:` in the recipe) is not part of it. A refusal that exists only
/// with the layer, such as a purpose the layer declares, gets no advice, and a
/// layer that removes a serving kind is not seen either.
pub fn for_recipe(root: &Path, directory: &Path, assembly: &str) -> Option<Advice> {
    let manifest = package::manifest_at(directory).ok()?;
    let recipe = crate::assembly::read(root, directory, &manifest, assembly).ok()?;
    held(root, directory, &manifest, recipe)
}

/// The reading both recipe paths share, over a recipe already held to the
/// package directory it selects from.
fn held(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    recipe: crate::assembly::Assembly,
) -> Option<Advice> {
    let consumer = Consumer {
        package: recipe.from.package.clone(),
        version: recipe.from.version.clone(),
        bundles: recipe.from.bundles.clone(),
        digest: None,
        location: None,
        overlay: None,
        corpus_roots: Vec::new(),
        corpus_root_ids: Vec::new(),
        // A published source declares no namespace (HW-DR-0025), so the one
        // that the publisher's own declaration states never reaches it.
        namespace: None,
        harness: Ok(None),
        exclusions: Vec::new(),
        sites: Vec::new(),
        engine: None,
        engine_label: None,
        descriptor_committed: true,
        delivered: Vec::new(),
    };
    let at = crate::spelling::slash(recipe.at.strip_prefix(root).unwrap_or(&recipe.at));
    derive(
        root,
        directory,
        manifest,
        &consumer,
        Selection::Recipe(at),
        &|trial| taxonomy_at(root, directory, manifest, trial),
    )
}

/// [`for_recipe`], with the package located the way a refused
/// `headwater taxonomy publish --assembly` located it: the `--from` directory,
/// else the package `--package` names, else the package this repository
/// consumes. `None` wherever a step does not read.
///
/// A recipe outside its package (HW-DR-0145) is located the way
/// [`package::publish_recipe`] locates it: the recipe directory, then upstream
/// by `--from` or by the recipe's `from.package`, then
/// [`crate::assembly::pinned`]. An upstream that does not match `from.digest`
/// is never read for advice, so the reader sees the digest refusal alone.
pub fn for_publish(
    root: &Path,
    named: Option<&str>,
    from: Option<&Path>,
    assembly: &str,
) -> Option<Advice> {
    if let Some(recipe_directory) = crate::assembly::recipe_directory(assembly) {
        let recipe = crate::assembly::recipe_at(&recipe_directory).ok()?;
        let directory = match from {
            Some(directory) => directory.to_path_buf(),
            None => package::find(root, &recipe.from.package).ok()?.0,
        };
        let (manifest, recipe) = crate::assembly::pinned(root, &directory, recipe).ok()?;
        return held(root, &directory, &manifest, recipe);
    }
    let directory = match from {
        Some(directory) => directory.to_path_buf(),
        None => {
            let name = match named {
                Some(name) => name.to_string(),
                None => package::consumer(root).ok()?.package,
            };
            package::located(root, &name)?.0
        }
    };
    for_recipe(root, &directory, assembly)
}

/// The reading both entry points share.
///
/// `resolved` is passed rather than chosen here because the two callers reach a
/// package two ways. A corpus names its package and is held to the version it
/// pinned; a recipe holds a directory it was read out of and the pin was already
/// checked when the recipe was read. One traversal, two ways in.
///
/// The dangling names come first and alone. Only a selection that leaves no
/// name dangling is asked which purposes it leaves unserved.
fn derive(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    consumer: &Consumer,
    selection: Selection,
    resolved: &dyn Fn(&Consumer) -> Option<Mapping>,
) -> Option<Advice> {
    let taxonomy = resolved(consumer)?;
    let dangling = names(&taxonomy);
    let (missing, wanted) = if dangling.is_empty() {
        (Missing::Purposes, crate::rules::unserved(&taxonomy))
    } else {
        (Missing::Names, dangling)
    };
    if wanted.is_empty() {
        return None;
    }

    let contents = package::contents_of(manifest);
    let (_, shipped) = package::bundle_names(root, directory, &contents).ok()??;

    let mut bundles: Vec<Supplies> = Vec::new();
    for candidate in shipped {
        // A directory name that is not text is a bundle no consumer can write
        // into `bundles:`, so naming it would be advice nobody can take.
        let Some(candidate) = candidate.to_str() else {
            continue;
        };
        if consumer.bundles.iter().any(|held| held == candidate) {
            continue;
        }

        // The source list the consumer would have had: the package, the bundles
        // it already selected, this candidate, then its overlay. The candidate
        // sits where `package::selected` would have put it, because a candidate
        // resolved after the overlay answers a question no consumer can ask.
        let mut trial = consumer.clone();
        trial.bundles.push(candidate.to_string());

        // A candidate that collides with the base, or with a bundle already
        // selected, is not advice. Its refusal is about the candidate and the
        // reader asked about their own selection, so it is dropped here rather
        // than carried up in place of the refusal they are reading.
        let Some(resolution) = resolved(&trial) else {
            continue;
        };
        let supplies: Vec<String> = match missing {
            Missing::Names => {
                let remaining: BTreeSet<String> = names(&resolution).into_iter().collect();
                wanted
                    .iter()
                    .filter(|name| !remaining.contains(name.as_str()))
                    .cloned()
                    .collect()
            }
            // A purpose counts as served only if the trial still declares it
            // and a kind now serves it. `unserved` lists only declared
            // purposes, so a candidate that removed one would read as serving
            // it without the first test.
            Missing::Purposes => {
                let remaining: BTreeSet<String> =
                    crate::rules::unserved(&resolution).into_iter().collect();
                let declared = declared_purposes(&resolution);
                wanted
                    .iter()
                    .filter(|purpose| declared.contains(purpose.as_str()))
                    .filter(|purpose| !remaining.contains(purpose.as_str()))
                    .cloned()
                    .collect()
            }
        };
        if !supplies.is_empty() {
            bundles.push(Supplies {
                bundle: candidate.to_string(),
                names: supplies,
            });
        }
    }

    if bundles.is_empty() {
        return None;
    }
    let supplied: BTreeSet<&str> = bundles
        .iter()
        .flat_map(|one| one.names.iter().map(String::as_str))
        .collect();
    Some(Advice {
        package: consumer.package.clone(),
        missing,
        dangling: wanted.len(),
        supplied: supplied.len(),
        bundles,
        selection,
        selected: consumer.bundles.clone(),
    })
}

/// The taxonomy one selection resolves to.
///
/// `None` where the selection does not resolve at all. That is a different
/// refusal with a different remedy, and this module is about the two refusals
/// it can explain.
fn taxonomy(root: &Path, consumer: &Consumer) -> Option<Mapping> {
    Some(
        crate::resolve(&package::sources(root, consumer).ok()?)
            .ok()?
            .taxonomy,
    )
}

/// The same taxonomy out of a package directory the caller already holds.
///
/// [`package::sources_at`] is [`package::sources`] with the version-pin
/// comparison dropped, and dropping it is right here: a recipe's `from.package`
/// was held to the manifest it sits beside when the recipe was read, so a second
/// comparison would answer a question already answered.
fn taxonomy_at(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    consumer: &Consumer,
) -> Option<Mapping> {
    let sources = package::sources_at(root, directory, manifest, consumer).ok()?;
    Some(crate::resolve(&sources).ok()?.taxonomy)
}

/// The names one taxonomy leaves dangling, in the order the refusal reports
/// them, each one once.
fn names(taxonomy: &Mapping) -> Vec<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    crate::rules::dangling(taxonomy)
        .into_iter()
        .map(|found| found.name)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

/// The purposes one taxonomy declares.
fn declared_purposes(taxonomy: &Mapping) -> BTreeSet<String> {
    taxonomy
        .get("purposes")
        .and_then(|node| node.value.as_map())
        .map(|purposes| {
            purposes
                .iter()
                .map(|entry| entry.key.value.clone())
                .collect()
        })
        .unwrap_or_default()
}
