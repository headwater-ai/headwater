// SPDX-License-Identifier: Apache-2.0
//! The two declarations kind resolution reads, and nothing else.
//!
//! Kind resolution needs shelves, and it needs to know which kinds are abstract,
//! because [the taxonomy model](../../../../docs/spec/taxonomy-model.md#abstract-kinds)
//! says that no document resolves to one. This module reads exactly those two
//! declarations out of a resolved taxonomy and refuses what it cannot use.
//!
//! # What this is not
//!
//! It is not the meta-schema. The meta-schema is
//! [M2](https://github.com/headwater-ai/headwater/milestone/2), it owns shape,
//! and it validates a taxonomy source as a whole. Nothing here validates: a key
//! this module does not read passes through untouched, and a `shelves` block
//! that satisfies resolution can still be a taxonomy that `taxonomy validate`
//! rejects for a reason resolution never looks at. The engine README says the
//! same thing about the loader, for the same reason — a component that guesses
//! at shape is a second schema that nobody declared.
//!
//! It is also not the overlay resolver, which is
//! [#50](https://github.com/headwater-ai/headwater/issues/50). The input here is
//! an already-resolved taxonomy: one mapping of shelves, one mapping of kinds.
//! Where those two mappings come from is the caller's business.

use headwater_meta::pattern::Pattern;
use headwater_yaml::{core_schema, Mapping, Span, Value};

/// The resolved shelves, in declaration order.
#[derive(Clone, Debug, Default)]
pub struct Taxonomy {
    pub shelves: Vec<Shelf>,
    pub kinds: Vec<Kind>,
}

#[derive(Clone, Debug)]
pub struct Shelf {
    pub name: String,
    /// The name a reader sees where an emitter prints this shelf, where the
    /// declaration carries one. `None` is the shelf that declares none, and
    /// the fall-through to [`Shelf::name`] belongs to the emitter rather than
    /// here: a reading that filled this in would leave no caller able to tell
    /// a declared display name from a key that happens to read well.
    pub title: Option<String>,
    pub pattern: Pattern,
    /// `layout`, the template a file name on this shelf is written from, where
    /// the shelf declares one. `None` is the shelf that declares none, and it
    /// names each file from the slug alone.
    ///
    /// It arrives here because a check reads it:
    /// `headwater_check::claim::kind_takes_a_claim` decides which identifiers the
    /// claim store covers from this member, and `headwater_scaffold` reads the
    /// same member to write a file name. Two readings of one declaration would
    /// be the drift
    /// [principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)
    /// rules against, so this is the reader and there is no other.
    pub layout: Option<String>,
    /// `overridable`, the bound facets whose front-matter value may differ
    /// from the folder (HW-DR-0139). Every binding is strict unless the shelf
    /// names it here, so a taxonomy that writes none keeps every binding
    /// strict. `read_shelf` refuses a name the path does not bind.
    pub overridable: Vec<String>,
    /// `comment`, the form in which a file on this shelf that is not Markdown
    /// carries its front matter (HW-DR-0149). `None` is the shelf that
    /// declares none, and the census reads no such file on it as a document.
    pub comment: Option<headwater_doc::CommentStyle>,
    pub body: ShelfBody,
    /// The span of the shelf's name, which is what a finding about the
    /// *declaration* points at.
    pub span: Span,
}

/// Steps 2 and 3 of resolution, as a closed set.
///
/// [Q1](../../../../docs/spec/decisions.md#q1--implementation-language) gives
/// the reason for the shape: the classification outcome in the census is a
/// closed set, so a change to it becomes a compiler-generated list of the sites
/// to fix rather than a search.
#[derive(Clone, Debug)]
pub enum ShelfBody {
    /// The directory states the kind, so no facet may restate it.
    Homogeneous { kind: String },
    /// The directory admits several kinds, and a facet says which.
    Heterogeneous {
        discriminator: String,
        kinds: Vec<String>,
        /// The kind a document takes when it states no discriminator (#2104).
        /// It is always one of `kinds`, so a document that states the facet
        /// still chooses among them, and a value the shelf does not admit is
        /// still an error.
        default_kind: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub struct Kind {
    pub name: String,
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#abstract-kinds): an
    /// abstract kind is a kind that no document ever is.
    pub is_abstract: bool,
}

/// A declaration this module could not read, at the line that declared it.
#[derive(Clone, Debug)]
pub struct DeclarationError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for DeclarationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.span.start, self.message)
    }
}

impl std::error::Error for DeclarationError {}

impl Taxonomy {
    /// Read `shelves` and `kinds` from the root of a resolved taxonomy.
    ///
    /// Both are optional at this layer. A taxonomy with no shelves classifies
    /// nothing, which is a census in which every file is unshelved, and that is
    /// a true report rather than an error.
    pub fn read(root: &Mapping) -> Result<Self, Vec<DeclarationError>> {
        let mut errors = Vec::new();
        let mut taxonomy = Taxonomy::default();

        if let Some(shelves) = root.get("shelves") {
            match &shelves.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_shelf(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(shelf) => taxonomy.shelves.push(shelf),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!("`shelves` is {}, and it names shelves", other.kind_name()),
                    span: shelves.span,
                }),
            }
        }

        if let Some(kinds) = root.get("kinds") {
            match &kinds.value {
                Value::Map(map) => {
                    for entry in map {
                        taxonomy.kinds.push(Kind {
                            name: entry.key.value.clone(),
                            is_abstract: is_abstract(&entry.value.value),
                        });
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!("`kinds` is {}, and it names kinds", other.kind_name()),
                    span: kinds.span,
                }),
            }
        }

        // A default kind is the kind a document takes, and no document is an
        // abstract kind. The shelves are read before the kinds, so the check
        // runs here, where both are known.
        for shelf in &taxonomy.shelves {
            if let ShelfBody::Heterogeneous {
                default_kind: Some(default),
                ..
            } = &shelf.body
            {
                if taxonomy.kind(default).is_some_and(|kind| kind.is_abstract) {
                    errors.push(DeclarationError {
                        message: format!(
                            "shelf `{}` declares the abstract kind `{default}` as its \
                             `default_kind`, and no document is an abstract kind",
                            shelf.name
                        ),
                        span: shelf.span,
                    });
                }
            }
        }

        if errors.is_empty() {
            Ok(taxonomy)
        } else {
            Err(errors)
        }
    }

    pub fn kind(&self, name: &str) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.name == name)
    }
}

impl Shelf {
    /// Whether this shelf carries documents of a kind.
    ///
    /// A homogeneous shelf names one kind and a heterogeneous shelf names
    /// several, and every caller that asks the question wants both answers.
    pub fn carries(&self, kind: &str) -> bool {
        match &self.body {
            ShelfBody::Homogeneous { kind: named } => named == kind,
            ShelfBody::Heterogeneous { kinds, .. } => kinds.iter().any(|named| named == kind),
        }
    }
}

fn is_abstract(value: &Value) -> bool {
    value
        .as_map()
        .and_then(|map| core_schema::flag(map, "abstract"))
        .unwrap_or(false)
}

fn read_shelf(name: &str, value: &Value, span: Span) -> Result<Shelf, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "shelf `{name}` is {}, and a shelf is a mapping",
            value.kind_name()
        ),
        span,
    })?;

    let path = scalar(map, "path").ok_or_else(|| DeclarationError {
        message: format!("shelf `{name}` declares no `path`, so no file can reach it"),
        span,
    })?;

    // `homogeneous` is declared in every shelf this project has written, and the
    // body is what decides the meaning: a shelf that says it is homogeneous and
    // names no kind has said nothing. Reading the flag and then requiring the
    // matching body reports the disagreement instead of resolving it silently.
    let declared = core_schema::flag(map, "homogeneous");
    let homogeneous = declared.unwrap_or_else(|| map.get("kind").is_some());

    let body = if homogeneous {
        let kind = scalar(map, "kind").ok_or_else(|| DeclarationError {
            message: format!(
                "shelf `{name}` is homogeneous and names no `kind`, so placement states nothing"
            ),
            span,
        })?;
        if map.get("default_kind").is_some() {
            return Err(DeclarationError {
                message: format!(
                    "shelf `{name}` is homogeneous and declares a `default_kind`, \
                     and placement already states its kind `{kind}`"
                ),
                span,
            });
        }
        ShelfBody::Homogeneous { kind }
    } else {
        let discriminator = scalar(map, "discriminator").ok_or_else(|| DeclarationError {
            message: format!(
                "shelf `{name}` is heterogeneous and names no `discriminator`, \
                 so nothing says which kind a document is"
            ),
            span,
        })?;
        let kinds = sequence(map, "kinds").ok_or_else(|| DeclarationError {
            message: format!("shelf `{name}` is heterogeneous and names no `kinds`"),
            span,
        })?;
        let default_kind = scalar(map, "default_kind");
        if let Some(default) = &default_kind {
            if !kinds.contains(default) {
                return Err(DeclarationError {
                    message: format!(
                        "shelf `{name}` declares the `default_kind` `{default}`, \
                         which is not one of its `kinds` ({})",
                        kinds.join(", ")
                    ),
                    span,
                });
            }
        }
        ShelfBody::Heterogeneous {
            discriminator,
            kinds,
            default_kind,
        }
    };

    // In its plain form, with no `.` segment: every reader of a shelf builds
    // its directory from the source of this pattern (#2528).
    let path = headwater_meta::pattern::plain(&path);
    let pattern = Pattern::shelf(&path);
    let overridable = sequence(map, "overridable").unwrap_or_default();
    for facet in &overridable {
        if !pattern.bound().iter().any(|(_, bound)| bound == facet) {
            return Err(DeclarationError {
                message: format!(
                    "shelf `{name}` declares `{facet}` overridable, \
                     and its path `{path}` binds no `{{{facet}}}` segment"
                ),
                span,
            });
        }
    }

    // The meta-schema refuses a value outside the set at validate time, and
    // this refuses it again for a source that was never validated, at the
    // shelf, as `default_kind` is refused.
    let comment =
        match scalar(map, "comment") {
            None => None,
            Some(value) => Some(headwater_doc::CommentStyle::named(&value).ok_or_else(|| {
                DeclarationError {
                    message: format!(
                        "shelf `{name}` declares the comment form `{value}`, \
                     which is not one of {}",
                        headwater_doc::CommentStyle::ALL
                            .map(headwater_doc::CommentStyle::name)
                            .join(", ")
                    ),
                    span,
                }
            })?),
        };

    Ok(Shelf {
        name: name.to_string(),
        title: scalar(map, "title"),
        pattern,
        layout: scalar(map, "layout"),
        overridable,
        comment,
        body,
        span,
    })
}

fn scalar(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|value| value.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

fn sequence(map: &Mapping, key: &str) -> Option<Vec<String>> {
    let items = map.get(key)?.value.as_seq()?;
    Some(
        items
            .iter()
            .filter_map(|item| item.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(source: &str) -> Result<Taxonomy, Vec<DeclarationError>> {
        let root = headwater_yaml::load(source).expect("the fixture loads");
        Taxonomy::read(root.value.as_map().expect("a mapping"))
    }

    const SOURCE: &str = "\
kinds:
  governed_document: {abstract: true}
  design_spec: {is_a: governed_document}
  evaluation: {is_a: governed_document}
shelves:
  spec_series:
    path: docs/spec/**
    homogeneous: false
    discriminator: doc_type
    kinds: [design_spec, decision_register]
  evaluations:
    path: docs/evaluations/**
    homogeneous: true
    kind: evaluation
";

    #[test]
    fn both_shelf_bodies_read() {
        let taxonomy = read(SOURCE).expect("reads");
        assert_eq!(taxonomy.shelves.len(), 2);
        match &taxonomy.shelves[0].body {
            ShelfBody::Heterogeneous {
                discriminator,
                kinds,
                ..
            } => {
                assert_eq!(discriminator, "doc_type");
                assert_eq!(kinds, &["design_spec", "decision_register"]);
            }
            other => panic!("{other:?}"),
        }
        match &taxonomy.shelves[1].body {
            ShelfBody::Homogeneous { kind } => assert_eq!(kind, "evaluation"),
            other => panic!("{other:?}"),
        }
    }

    /// The declared display name reaches the reading, and the shelf that
    /// declares none reads as `None` rather than as its own key.
    ///
    /// Both halves in one case on purpose. A reading that filled the key in
    /// would satisfy the first assertion and fail the second, and it is the
    /// second that keeps the fall-through in one place —
    /// `headwater_generate::shelf_label` — where three emitters read it.
    #[test]
    fn a_declared_display_name_is_read_and_an_undeclared_one_is_not_invented() {
        let taxonomy = read(&SOURCE.replace(
            "  spec_series:\n",
            "  spec_series:\n    title: The specification series\n",
        ))
        .expect("reads");
        assert_eq!(
            taxonomy.shelves[0].title.as_deref(),
            Some("The specification series")
        );
        assert_eq!(taxonomy.shelves[1].title, None);
    }

    #[test]
    fn an_abstract_kind_is_read_as_one() {
        let taxonomy = read(SOURCE).expect("reads");
        assert!(
            taxonomy
                .kind("governed_document")
                .expect("declared")
                .is_abstract
        );
        assert!(!taxonomy.kind("design_spec").expect("declared").is_abstract);
        assert!(taxonomy.kind("playbook").is_none());
    }

    #[test]
    fn a_shelf_that_says_nothing_about_its_kinds_is_refused_at_its_own_line() {
        let errors = read("shelves:\n  broken:\n    path: docs/**\n    homogeneous: true\n")
            .expect_err("refused");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].span.start.line, 2);
        assert!(
            errors[0].to_string().contains("names no `kind`"),
            "{}",
            errors[0]
        );
    }

    /// `default_kind` is read on a heterogeneous shelf, and a shelf that
    /// declares none reads as `None`.
    #[test]
    fn a_default_kind_is_read_on_a_heterogeneous_shelf() {
        let taxonomy = read(&SOURCE.replace(
            "    kinds: [design_spec, decision_register]\n",
            "    kinds: [design_spec, decision_register]\n    default_kind: design_spec\n",
        ))
        .expect("reads");
        match &taxonomy.shelves[0].body {
            ShelfBody::Heterogeneous { default_kind, .. } => {
                assert_eq!(default_kind.as_deref(), Some("design_spec"));
            }
            other => panic!("{other:?}"),
        }
        match &read(SOURCE).expect("reads").shelves[0].body {
            ShelfBody::Heterogeneous { default_kind, .. } => assert_eq!(default_kind, &None),
            other => panic!("{other:?}"),
        }
    }

    /// Placement already states the kind of a homogeneous shelf, so a default
    /// there is a second statement of it.
    #[test]
    fn a_default_kind_on_a_homogeneous_shelf_is_refused_at_its_own_line() {
        let errors = read(&SOURCE.replace(
            "    kind: evaluation\n",
            "    kind: evaluation\n    default_kind: evaluation\n",
        ))
        .expect_err("refused");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].span.start.line, 11);
        assert!(
            errors[0].to_string().contains("homogeneous")
                && errors[0].to_string().contains("default_kind"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn a_default_kind_the_shelf_does_not_admit_is_refused() {
        let errors = read(&SOURCE.replace(
            "    kinds: [design_spec, decision_register]\n",
            "    kinds: [design_spec, decision_register]\n    default_kind: evaluation\n",
        ))
        .expect_err("refused");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].span.start.line, 6);
        assert!(
            errors[0]
                .to_string()
                .contains("not one of its `kinds` (design_spec, decision_register)"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn an_abstract_default_kind_is_refused() {
        let errors = read(&SOURCE.replace(
            "    kinds: [design_spec, decision_register]\n",
            "    kinds: [design_spec, governed_document]\n    default_kind: governed_document\n",
        ))
        .expect_err("refused");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].to_string().contains("abstract"), "{}", errors[0]);
    }

    /// `overridable` names the bound facets whose stated value may differ
    /// from the folder (HW-DR-0139). A shelf that writes none keeps every
    /// binding strict.
    #[test]
    fn an_overridable_bound_facet_is_read() {
        let taxonomy = read(&SOURCE.replace(
            "    path: docs/evaluations/**\n",
            "    path: docs/evaluations/{area}/**\n    overridable: [area]\n",
        ))
        .expect("reads");
        assert_eq!(taxonomy.shelves[1].overridable, ["area"]);
        assert!(read(SOURCE).expect("reads").shelves[1]
            .overridable
            .is_empty());
    }

    /// A shelf may declare the comment form a file on it that is not
    /// Markdown carries its front matter in (HW-DR-0149). A shelf that
    /// declares none reads no such file.
    #[test]
    fn a_declared_comment_form_is_read() {
        for (value, style) in [
            ("hash", headwater_doc::CommentStyle::Hash),
            ("double_dash", headwater_doc::CommentStyle::DoubleDash),
        ] {
            let taxonomy = read(&SOURCE.replace(
                "    path: docs/evaluations/**\n",
                &format!("    path: docs/evaluations/**\n    comment: {value}\n"),
            ))
            .expect("reads");
            assert_eq!(taxonomy.shelves[1].comment, Some(style));
        }
        assert_eq!(read(SOURCE).expect("reads").shelves[1].comment, None);
    }

    /// A value outside the set is refused at the shelf, and a literal `#` is
    /// one: it is the reason the values are named.
    #[test]
    fn an_unknown_comment_form_is_refused_at_the_shelf() {
        let errors = read(&SOURCE.replace(
            "    path: docs/evaluations/**\n",
            "    path: docs/evaluations/**\n    comment: \"//\"\n",
        ))
        .expect_err("refused");
        assert_eq!(errors.len(), 1, "{errors:?}");
        let message = errors[0].to_string();
        assert!(
            message.contains("comment form `//`") && message.contains("hash, double_dash"),
            "{message}"
        );
        let shelf_line = SOURCE
            .lines()
            .position(|line| line.trim_end() == "  evaluations:")
            .expect("the shelf is declared")
            + 1;
        assert_eq!(errors[0].span.start.line, shelf_line);
    }

    /// A facet the path does not bind has no folder to override, so naming
    /// it is a mistake the declaration can see.
    #[test]
    fn an_overridable_facet_the_path_does_not_bind_is_refused() {
        let errors = read(&SOURCE.replace(
            "    path: docs/evaluations/**\n",
            "    path: docs/evaluations/{area}/**\n    overridable: [team]\n",
        ))
        .expect_err("refused");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].to_string().contains("`team` overridable")
                && errors[0].to_string().contains("binds no `{team}`"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn declaration_order_is_kept_because_a_report_is_read_by_a_person() {
        let taxonomy = read(SOURCE).expect("reads");
        let names: Vec<&str> = taxonomy.shelves.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["spec_series", "evaluations"]);
    }
}
