// SPDX-License-Identifier: Apache-2.0
//! What `headwater route` prints, over a query surface the caller loaded.
//!
//! The binary loads the corpus at front-matter depth and passes the surface
//! here (#2225). The answer is one function of the surface, so a test can put
//! a surface loaded at full depth through the same function and compare the
//! two answers byte for byte. A second copy of this logic in the test would
//! hold the copy, and not the verb.

use headwater_census::walk::Corpus;
use headwater_check::paint::ColorMode;
use headwater_query::{Budget, Surface};
use std::path::Path;

/// What one call of `headwater route` asks about.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// The task description: every word after the verb, with a space between.
    pub task: &'a str,
    /// Each value of `--path`, which the route reads as one path whole and
    /// never as the words of a task (#2649).
    pub paths: &'a [String],
}

impl<'a> Asked<'a> {
    /// A task description with no path beside it.
    pub fn task(task: &'a str) -> Self {
        Asked { task, paths: &[] }
    }
}

/// The text `headwater route` prints on standard output for `asked`, as text
/// or as the JSON document.
///
/// `consumer` names the corpus roots and exclusions, so the tree this asks
/// about is the tree the load walked.
pub fn answer(
    surface: &Surface<'_>,
    consumer: &headwater_resolve::package::Consumer,
    root: &Path,
    asked: Asked<'_>,
    budget: Budget,
    json: bool,
    color: ColorMode,
) -> String {
    let corpus = Corpus::declared(root, &consumer.corpus_roots, &consumer.exclusions);
    // The route asks the tree whether a word of the task names a path as
    // written, so `tools/a:b.sh` is read as that file wherever it exists
    // (#953). It costs at most one metadata call per reading of a word, and a
    // task holds a few dozen words.
    let tree = |path: &str| match std::fs::metadata(corpus.base.join(path)) {
        Ok(metadata) if metadata.is_dir() => headwater_query::Entry::Directory,
        Ok(_) => headwater_query::Entry::File,
        Err(_) => headwater_query::Entry::Absent,
    };
    // A path that reaches its file through a symlink inside the root is read as
    // that file too, so an edit through the link names the documents that
    // govern the file (#1433). A link that dangles, loops or leaves the root
    // gives nothing, and the path is read as written.
    let real = |path: &str| headwater_census::walk::real_within(&corpus.base, path);
    let mut route = surface.route_paths(asked.task, asked.paths, budget, &tree, &real);
    // Git is read only where the route named an ungoverned path, so a route
    // that named none runs no version control command (#953).
    if !route.ungoverned.is_empty() {
        route.retain_unignored(&headwater_graph::scope::Ignored::read(&corpus.base));
    }
    // One route, rendered two ways, and the JSON document carries the text form
    // inside it. `.claude/hooks/intent.sh` is the caller that needs both out of
    // one run: it decides on the pointer set and then puts the report a person
    // reads into an agent's context.
    match json {
        true => headwater_query::json::route(&route),
        false => route.render(color),
    }
}
