// SPDX-License-Identifier: Apache-2.0
//! The corpus namespace (#2029): one `namespace:` at the top of the adopter's
//! overlay, copied into every identifier scheme that states none of its own.
//!
//! HW-DR-0025 is the contract: a published source declares no namespace, and
//! the corpus that adopts it declares one in its consumer declaration or in its
//! overlay (#2579). The adopter's overlay is the one source that may carry the
//! key, and a scheme's own namespace always wins over both.
//!
//! The base is the validate fixture `a-scheme-that-names-nobody`: `open_id`
//! omits its namespace, as a package does, and `answered_with_nothing_id`
//! writes the empty string, as a consumer answering with nobody does.

use headwater_resolve::namespace::awaited;
use headwater_resolve::render::render;
use headwater_resolve::{resolve, resolve_corpus, Resolution, ResolveError, Role, Source};
use headwater_yaml::{Scalar, Span, Spanned, Style};

const BASE: &str = include_str!("../fixtures/validate/a-scheme-that-names-nobody/base.yml");

fn base() -> Source {
    Source::from_text("base.yml", Role::Taxonomy, BASE).expect("the base loads")
}

fn overlay(name: &str, text: &str) -> Source {
    Source::from_text(name, Role::Overlay, text).expect("the overlay loads")
}

/// The namespace `identifier_schemes.<scheme>` carries in the resolved
/// taxonomy, if any.
fn namespace_of(resolution: &Resolution, scheme: &str) -> Option<String> {
    resolution
        .taxonomy
        .get("identifier_schemes")
        .and_then(|schemes| schemes.value.as_map())
        .and_then(|schemes| schemes.get(scheme))
        .and_then(|body| body.value.as_map())
        .and_then(|body| body.get("namespace"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

fn texts(errors: &[ResolveError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

/// The overlay that answers `answered_with_nothing_id` on its own and leaves
/// `open_id` to the corpus key.
const OWN_AND_CORPUS: &str =
    "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n";

/// (a) A scheme's own namespace wins over the corpus key, and a scheme that
/// states none takes the corpus key.
#[test]
fn a_schemes_own_namespace_wins_over_the_corpus_one() {
    let resolution = resolve(&[base(), overlay("overlay.yml", OWN_AND_CORPUS).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "open_id").as_deref(),
        Some("ACME")
    );
    assert_eq!(
        namespace_of(&resolution, "answered_with_nothing_id").as_deref(),
        Some("OWN")
    );
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
    // One `namespace` line per scheme in what the lock renders: a fill that
    // appended a second key beside a scheme's own would read as `OWN` through
    // a lookup and still write two lines.
    let rendered = render(&resolution.taxonomy);
    assert_eq!(rendered.matches("namespace: ").count(), 2, "{rendered}");
}

/// The order mutant of (a): the key written after the operation rather than
/// before it, and the adopter given before a bundle rather than after it,
/// resolve to the same taxonomy.
#[test]
fn the_corpus_namespace_does_not_depend_on_where_it_is_written() {
    let bundle = || {
        overlay(
            "bundle.yml",
            "add:\n  purposes.extra: {intent: say something else}\n",
        )
        .selected_as("extra")
    };
    let after_operation =
        "override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\nnamespace: ACME\n";
    let first = resolve(&[
        base(),
        bundle(),
        overlay("overlay.yml", OWN_AND_CORPUS).adopter(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    let second = resolve(&[
        base(),
        overlay("overlay.yml", after_operation).adopter(),
        bundle(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(render(&first.taxonomy), render(&second.taxonomy));
    assert_eq!(namespace_of(&second, "open_id").as_deref(), Some("ACME"));
}

/// A scheme an overlay adds with no namespace is covered too, because the fill
/// runs after the merge.
#[test]
fn a_scheme_an_overlay_adds_takes_the_corpus_namespace() {
    let text = "namespace: ACME\nadd:\n  identifier_schemes.added_id: {pattern: \"{namespace}-ADD-{seq:04d}\", allocation: reconcile-first}\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n";
    let resolution = resolve(&[base(), overlay("overlay.yml", text).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "added_id").as_deref(),
        Some("ACME")
    );
}

/// (b) An explicit `namespace: ""` on a scheme is the scheme's own value, so
/// the corpus key does not replace it, and it is still refused as naming
/// nobody. The scheme that states none takes the corpus key and is not refused.
#[test]
fn an_explicit_empty_namespace_on_a_scheme_is_still_refused() {
    let resolution = resolve(&[
        base(),
        overlay("overlay.yml", "namespace: ACME\n").adopter(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "answered_with_nothing_id").as_deref(),
        Some("")
    );
    let refused = texts(&resolution.validate());
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("which names nobody"), "{refused:?}");
    assert!(!refused[0].contains("carries no namespace"), "{refused:?}");
}

/// (c) HW-DR-0025 as a test against the new key: a bundle that carries the key
/// is refused, and the refusal names the ruling. So is an overlay that is
/// neither a bundle nor the adopter's, and so is an assembly's hub layer,
/// which takes the adopter's order and not its permission (HW-DR-0145).
#[test]
fn a_published_source_that_carries_the_corpus_namespace_is_refused() {
    for source in [
        overlay("bundle.yml", "namespace: ACME\nadd: {}\n").selected_as("named"),
        overlay("glue.yml", "namespace: ACME\nadd: {}\n"),
        overlay("hub.yml", "namespace: ACME\nadd: {}\n").hub(),
    ] {
        let name = source.name.clone();
        let refused = resolve(&[base(), source]).expect_err("a published source is refused");
        let refused = texts(&refused);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(refused[0].contains("HW-DR-0025"), "{name}: {refused:?}");
        assert!(
            refused[0].contains("a published source declares no namespace"),
            "{name}: {refused:?}"
        );
    }
}

/// (d) A corpus key of the empty string is refused at the key, and no scheme
/// inherits it.
#[test]
fn an_empty_corpus_namespace_is_refused() {
    let refused = resolve(&[
        base(),
        overlay("overlay.yml", "namespace: \"\"\n").adopter(),
    ])
    .expect_err("an empty corpus namespace is refused");
    let refused = texts(&refused);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("names nobody"), "{refused:?}");
}

/// With no corpus key, nothing changes: the scheme that states none is still
/// refused, and the refusal names the one line that covers every scheme.
#[test]
fn with_no_corpus_namespace_the_refusal_names_the_one_line_remedy() {
    let resolution =
        resolve(&[base()]).unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(namespace_of(&resolution, "open_id"), None);
    let refused = texts(&resolution.validate());
    let absent: Vec<&String> = refused
        .iter()
        .filter(|text| text.contains("carries no namespace after resolution"))
        .collect();
    assert_eq!(absent.len(), 1, "{refused:?}");
    assert!(
        absent[0].contains(
            "Write `namespace: <PREFIX>` under `corpus:` in `.headwater/taxonomy.yml` to cover \
             every scheme that states none. The same line at the top of the overlay also works"
        ),
        "{refused:?}"
    );
    assert!(
        absent[0].contains("`identifier_schemes.open_id.namespace: <PREFIX>`"),
        "{refused:?}"
    );
}

// --- the namespace that the consumer declaration states (#2579) -------------

/// `corpus.namespace` as `package::consumer` reads it.
fn stated(text: &str, style: Style) -> Spanned<Scalar> {
    Spanned::new(
        Scalar {
            text: text.to_string(),
            style,
        },
        Span::default(),
    )
}

/// `sources` under a declaration that states `namespace` and the root `docs`.
fn under(
    sources: &[Source],
    namespace: Option<&Spanned<Scalar>>,
) -> Result<Resolution, Vec<ResolveError>> {
    let consumer = headwater_resolve::Consumer {
        namespace: namespace.cloned(),
        ..crate::selection::consumer(&[], None)
    };
    resolve_corpus(sources, &consumer)
}

/// The overlay that answers the empty scheme on its own, with `corpus` as the
/// text above its operations.
fn answering(corpus: &str) -> Source {
    let text = format!(
        "{corpus}override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n"
    );
    overlay("overlay.yml", &text).adopter()
}

/// The declared value reaches every scheme that states none, a scheme's own
/// value wins over it, and the taxonomy is the one that an overlay stating the
/// same value resolves to, whatever style the value was written in.
#[test]
fn a_declared_namespace_fills_as_the_overlay_one_does() {
    for (written, text, style) in [
        ("ACME", "ACME", Style::Plain),
        ("\"ACME\"", "ACME", Style::DoubleQuoted),
        ("\"123\"", "123", Style::DoubleQuoted),
        ("123", "123", Style::Plain),
        ("NO", "NO", Style::Plain),
        ("AC ME", "AC ME", Style::Plain),
    ] {
        let declared = under(&[base(), answering("")], Some(&stated(text, style)))
            .unwrap_or_else(|errors| panic!("{written}: it resolves: {:?}", texts(&errors)));
        assert_eq!(namespace_of(&declared, "open_id").as_deref(), Some(text));
        assert_eq!(
            namespace_of(&declared, "answered_with_nothing_id").as_deref(),
            Some("OWN")
        );
        assert_eq!(declared.declared_namespace.as_deref(), Some(text));

        let corpus = format!("namespace: {written}\n");
        let from_overlay = under(&[base(), answering(&corpus)], None)
            .unwrap_or_else(|errors| panic!("{written}: it resolves: {:?}", texts(&errors)));
        assert_eq!(
            render(&declared.taxonomy),
            render(&from_overlay.taxonomy),
            "{written}: one taxonomy whichever file states the value"
        );
        assert_eq!(
            from_overlay.declared_namespace, None,
            "{written}: the overlay's value is not a declared one"
        );
    }
}

/// Both files state one value, in two styles: it is accepted, because the
/// comparison reads the decoded text.
#[test]
fn an_equal_namespace_in_both_files_is_accepted() {
    for corpus in ["namespace: ACME\n", "namespace: \"ACME\"\n"] {
        let resolution = under(
            &[base(), answering(corpus)],
            Some(&stated("ACME", Style::Plain)),
        )
        .unwrap_or_else(|errors| panic!("{corpus}: it resolves: {:?}", texts(&errors)));
        assert_eq!(
            namespace_of(&resolution, "open_id").as_deref(),
            Some("ACME")
        );
        assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
    }
}

/// Both files state one and they differ: neither wins, and the one refusal
/// names both values and both files. Case counts, because an identifier is
/// compared with its case.
#[test]
fn two_different_namespaces_are_refused_with_both_values_and_both_files() {
    for (declared, written) in [("ACME", "BETA"), ("ACME", "acme"), ("BETA", "ACME")] {
        let refused = under(
            &[base(), answering(&format!("namespace: {written}\n"))],
            Some(&stated(declared, Style::Plain)),
        )
        .expect_err("two namespaces are refused");
        assert_eq!(refused.len(), 1, "{:?}", texts(&refused));
        assert_eq!(refused[0].source, "overlay.yml");
        let text = refused[0].to_string();
        for named in [
            format!("`{declared}`"),
            format!("`{written}`"),
            "`corpus.namespace` in `.headwater/taxonomy.yml`".to_string(),
            "overlay.yml".to_string(),
        ] {
            assert!(text.contains(&named), "the refusal names {named}: {text}");
        }
    }
}

/// A scheme's own `namespace` in the overlay is an operation on that scheme and
/// not a second corpus namespace, so it conflicts with nothing.
#[test]
fn a_schemes_own_namespace_is_no_conflict_with_the_declared_one() {
    let text = "add:\n  identifier_schemes.open_id.namespace: HW\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n";
    let resolution = under(
        &[base(), overlay("overlay.yml", text).adopter()],
        Some(&stated("ACME", Style::Plain)),
    )
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(namespace_of(&resolution, "open_id").as_deref(), Some("HW"));
}

/// HW-DR-0025 stands where the declaration states the same value: a bundle, a
/// glue overlay and a hub layer are still refused for the key.
#[test]
fn a_declared_namespace_lets_no_published_source_carry_one() {
    for source in [
        overlay("bundle.yml", "namespace: ACME\nadd: {}\n").selected_as("named"),
        overlay("glue.yml", "namespace: ACME\nadd: {}\n"),
        overlay("hub.yml", "namespace: ACME\nadd: {}\n").hub(),
    ] {
        let name = source.name.clone();
        let refused = under(&[base(), source], Some(&stated("ACME", Style::Plain)))
            .expect_err("a published source is refused");
        let refused = texts(&refused);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].contains("a published source declares no namespace"),
            "{name}: {refused:?}"
        );
    }
}

/// The publisher's reading takes no declaration, so what it resolves carries no
/// namespace.
#[test]
fn a_publisher_resolves_with_no_declared_namespace() {
    let resolution =
        resolve(&[base()]).unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(resolution.declared_namespace, None);
    assert_eq!(namespace_of(&resolution, "open_id"), None);
}

// --- the corpus namespace in a shelf path and layout (#2339) ----------------
//
// A shelf `path` and `layout` may write `{namespace}` and `{namespace_lower}`.
// `resolve` fills both from the corpus namespace into the lock, so one overlay
// text serves every corpus that declares its own `namespace:`. A scheme's own
// namespace never reaches a shelf.

/// The text `shelves.<shelf>.<member>` carries in the resolved taxonomy.
fn shelf_member(resolution: &Resolution, shelf: &str, member: &str) -> Option<String> {
    resolution
        .taxonomy
        .get("shelves")
        .and_then(|shelves| shelves.value.as_map())
        .and_then(|shelves| shelves.get(shelf))
        .and_then(|body| body.value.as_map())
        .and_then(|body| body.get(member))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// Each refusal prefixed with the address it is raised at, which its text
/// does not carry.
fn located(errors: &[ResolveError]) -> Vec<String> {
    errors
        .iter()
        .map(|error| format!("{}: {error}", error.at))
        .collect()
}

/// An adopter's overlay that writes `path` and `layout` on the base
/// `decisions` shelf, with `namespace` as its corpus namespace when one is
/// given. It answers the empty scheme on its own, so the only finding left is
/// the one a case is about.
fn shelf_overlay(namespace: Option<&str>, path: &str, layout: &str) -> Source {
    let corpus = namespace.map_or(String::new(), |value| format!("namespace: \"{value}\"\n"));
    let text = format!(
        "{corpus}override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n  \
         shelves.decisions.path: \"{path}\"\n  shelves.decisions.layout: \"{layout}\"\n"
    );
    overlay("overlay.yml", &text).adopter()
}

/// (1) The adopter's full form keeps its facet binding: `{domain}` survives
/// the fill, and only the namespace placeholder takes the corpus value.
#[test]
fn the_adopter_shelf_keeps_its_facet_binding_and_takes_the_corpus_namespace() {
    let text = "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n  shelves.decisions.path: \"docs/design/{domain}/{namespace_lower}-*.md\"\nadd:\n  facets.domain: {type: string, required: false, volatility: stable}\n";
    let resolution = resolve(&[base(), overlay("overlay.yml", text).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        shelf_member(&resolution, "decisions", "path").as_deref(),
        Some("docs/design/{domain}/acme-*.md")
    );
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
}

/// (2) With no corpus namespace, a shelf that writes the placeholder is
/// refused once for each member that writes it, and the refusal names the
/// one-line remedy, not the in-segment refusal of a facet.
#[test]
fn a_shelf_that_writes_the_namespace_with_no_corpus_namespace_is_refused() {
    let text = "override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n  shelves.decisions.path: \"docs/decisions/{namespace_lower}-*.md\"\n  shelves.decisions.layout: \"{namespace_lower}-{seq:04d}-{slug}.md\"\nadd:\n  identifier_schemes.open_id.namespace: OWN\n";
    let resolution = resolve(&[base(), overlay("overlay.yml", text).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    let refused = located(&resolution.validate());
    assert_eq!(refused.len(), 2, "{refused:?}");
    for (text, member) in refused.iter().zip(["path", "layout"]) {
        assert!(
            text.contains(&format!("shelves.decisions.{member}")),
            "{member}: {refused:?}"
        );
        assert!(
            text.contains("this corpus declares none"),
            "{member}: {refused:?}"
        );
        assert!(
            text.contains(
                "Write `namespace: <PREFIX>` under `corpus:` in `.headwater/taxonomy.yml`. The \
                 same line at the top of the overlay also works"
            ),
            "{member}: {refused:?}"
        );
        assert!(
            !text.contains("binds a facet only as a whole segment"),
            "{member}: {refused:?}"
        );
    }
}

/// (3) A scheme that states its own namespace keeps it, and the shelf still
/// takes the corpus namespace: a shelf can carry several kinds, so it reads
/// no scheme.
#[test]
fn a_schemes_own_namespace_does_not_reach_a_shelf() {
    let text = "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: HW\n  shelves.decisions.path: \"docs/decisions/{namespace_lower}-*.md\"\n";
    let resolution = resolve(&[base(), overlay("overlay.yml", text).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "answered_with_nothing_id").as_deref(),
        Some("HW")
    );
    assert_eq!(
        namespace_of(&resolution, "open_id").as_deref(),
        Some("ACME")
    );
    assert_eq!(
        shelf_member(&resolution, "decisions", "path").as_deref(),
        Some("docs/decisions/acme-*.md")
    );
}

/// (4) A format specifier is refused, and so is a corpus namespace that cannot
/// sit inside one path segment, but only where a shelf reads it.
#[test]
fn a_specifier_and_a_namespace_no_segment_can_hold_are_refused() {
    let refused = resolve(&[
        base(),
        shelf_overlay(
            Some("ACME"),
            "docs/decisions/{namespace:04d}-*.md",
            "{seq:04d}-{slug}.md",
        ),
    ])
    .expect_err("a specifier is refused");
    let refused = located(&refused);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("shelves.decisions.path"), "{refused:?}");
    assert!(refused[0].contains("{namespace:04d}"), "{refused:?}");

    let refused = resolve(&[
        base(),
        shelf_overlay(
            Some("ACME"),
            "docs/decisions/**",
            "{namespace_lower:x}-{slug}.md",
        ),
    ])
    .expect_err("a specifier on the lower form is refused");
    let refused = located(&refused);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("shelves.decisions.layout"),
        "{refused:?}"
    );

    for value in ["AC/ME", "AC ME", "..", "AC*"] {
        let refused = resolve(&[
            base(),
            shelf_overlay(
                Some(value),
                "docs/decisions/{namespace_lower}-*.md",
                "{seq:04d}-{slug}.md",
            ),
        ])
        .expect_err("a namespace no segment can hold is refused where a shelf reads it");
        let refused = located(&refused);
        assert_eq!(refused.len(), 1, "{value}: {refused:?}");
        assert!(
            refused[0].contains(&format!("`{value}`")),
            "{value}: {refused:?}"
        );
        assert!(
            refused[0].contains("shelves.decisions.path"),
            "{value}: {refused:?}"
        );
    }

    // The same value with no shelf that reads it resolves.
    resolve(&[
        base(),
        shelf_overlay(Some("AC/ME"), "docs/decisions/**", "{seq:04d}-{slug}.md"),
    ])
    .unwrap_or_else(|errors| {
        panic!(
            "an identifier-only namespace resolves: {:?}",
            texts(&errors)
        )
    });
}

/// (5) The publisher's reading: a package whose shelves write the placeholder,
/// in a segment and as a whole segment, is refused by no rule, and the
/// taxonomy it would publish still holds the placeholders for each consumer
/// to fill.
#[test]
fn a_publisher_reads_the_placeholder_under_the_deferred_namespace() {
    let text = "override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n  shelves.decisions.path: \"docs/decisions/{namespace_lower}-*.md\"\n  shelves.decisions.layout: \"{namespace_lower}-{seq:04d}-{slug}.md\"\nadd:\n  shelves.grouped: {path: \"docs/{namespace}/**\", homogeneous: true, kind: decision}\n";
    let resolution = resolve(&[base(), overlay("bundle.yml", text).selected_as("named")])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        shelf_member(&resolution, "decisions", "path").as_deref(),
        Some("docs/decisions/{namespace_lower}-*.md")
    );
    assert_eq!(
        shelf_member(&resolution, "grouped", "path").as_deref(),
        Some("docs/{namespace}/**")
    );
    let taxonomy = &resolution.taxonomy;
    assert_eq!(
        texts(&headwater_resolve::rules::referential(taxonomy)),
        Vec::<String>::new()
    );
    assert_eq!(
        texts(&headwater_resolve::rules::publishable(taxonomy)),
        Vec::<String>::new()
    );
}

/// (6) `{namespace}` writes the corpus namespace as declared, beside
/// `{namespace_lower}`, which writes its ASCII lower case.
#[test]
fn the_upper_and_lower_placeholders_fill_side_by_side() {
    let resolution = resolve(&[
        base(),
        shelf_overlay(
            Some("ACME"),
            "docs/{namespace}/{namespace_lower}-*.md",
            "{namespace}-{seq:04d}-{slug}.md",
        ),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        shelf_member(&resolution, "decisions", "path").as_deref(),
        Some("docs/ACME/acme-*.md")
    );
    assert_eq!(
        shelf_member(&resolution, "decisions", "layout").as_deref(),
        Some("ACME-{seq:04d}-{slug}.md")
    );
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
}

/// (7) A shelf fills from the declared namespace as it does from the overlay's
/// (#2579).
#[test]
fn a_shelf_takes_the_declared_namespace() {
    let resolution = under(
        &[
            base(),
            shelf_overlay(
                None,
                "docs/{namespace}/{namespace_lower}-*.md",
                "{namespace_lower}-{seq:04d}-{slug}.md",
            ),
        ],
        Some(&stated("ACME", Style::Plain)),
    )
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        shelf_member(&resolution, "decisions", "path").as_deref(),
        Some("docs/ACME/acme-*.md")
    );
    assert_eq!(
        shelf_member(&resolution, "decisions", "layout").as_deref(),
        Some("acme-{seq:04d}-{slug}.md")
    );
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
}

/// What still waits for a corpus namespace after the merge (#2789): a scheme
/// that states none, or a shelf member that writes a placeholder. The empty
/// string is stated, and the resolve refuses it in its own words.
#[test]
fn a_merge_waits_for_a_corpus_namespace_by_an_open_scheme_or_a_shelf() {
    const ANSWERED: &str = "add:\n  identifier_schemes.open_id.namespace: OWN\n";
    for (label, text, waits) in [
        ("one scheme open", "add: {}\n".to_string(), true),
        ("every scheme answered", ANSWERED.to_string(), false),
        // The resolve refuses an absent namespace whatever the pattern writes.
        (
            "an open scheme whose pattern writes no namespace",
            format!(
                "{ANSWERED}  identifier_schemes.literal_id: {{pattern: \"ZZ-{{seq:04d}}\", allocation: reconcile-first}}\n"
            ),
            true,
        ),
        (
            "a shelf path",
            format!("{ANSWERED}override:\n  shelves.decisions.path: \"docs/{{namespace_lower}}/**\"\n"),
            true,
        ),
        (
            "a shelf layout",
            format!("{ANSWERED}override:\n  shelves.decisions.layout: \"{{namespace}}-{{sequence:02d}}-{{slug}}.md\"\n"),
            true,
        ),
    ] {
        let resolution = under(&[base(), overlay("overlay.yml", &text).adopter()], None)
        .unwrap_or_else(|errors| panic!("{label}: {:?}", texts(&errors)));
        assert_eq!(awaited(&resolution.taxonomy), waits, "{label}");
    }
}
