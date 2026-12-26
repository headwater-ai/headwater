// SPDX-License-Identifier: Apache-2.0
//! What `taxonomy validate` and `taxonomy resolve` say about a kind that a
//! relation admits and that names no identifier scheme (#2352, HW-DR-0183).
//!
//! Neither verb refuses it. The stock package ships one such kind, and a kind
//! whose documents carry an `id` that another tool wrote needs no scheme.

use headwater_census::shelves::Taxonomy;
use headwater_check::paint::ColorMode;
use headwater_check::{identity, Shape};
use headwater_graph::Declarations;

/// How many such kinds `taxonomy` declares, and the block that names them.
///
/// `None` where the taxonomy does not read as the declarations a check takes
/// from the lock, because no count was made and a zero would say one was.
pub fn block(taxonomy: &headwater_yaml::Mapping, mode: ColorMode) -> Option<(usize, String)> {
    let kinds = Taxonomy::read(taxonomy).ok()?;
    let relations = Declarations::read(taxonomy).ok()?;
    let shape = Shape::read(taxonomy).ok()?;
    let named = identity::schemeless(&relations, &shape, &kinds);
    let facet = headwater_graph::Config::default().identifier_facet;
    Some((named.len(), identity::render(&named, &facet, mode)))
}
