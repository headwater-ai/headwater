// SPDX-License-Identifier: Apache-2.0
//! Where in a corpus the value a migration step names actually sits.
//!
//! [`crate::subjects`] answers which documents a step names. That answer is
//! enough for a report and it is not enough for a write: a writer needs the
//! front-matter key that holds the old value, and it needs to be told when the
//! document holds no such key at all.
//!
//! # A mechanical step is not the same claim as a writable one
//!
//! [`headwater_resolve::migration::Application::over`] derives the mechanical
//! half from the target list, and that derivation is about the *payload*: one
//! target means nobody is asked anything. Whether a byte of a document can be
//! rewritten is a different question, about the *corpus*, and the census
//! answers it.
//!
//! A kind is the case where the two come apart. A homogeneous shelf carries the
//! kind by placement, so a document typed that way declares the kind nowhere
//! and there is no byte to rewrite. The remedy is to move the file, which is a
//! shelf question rather than a front-matter one. A heterogeneous shelf reads a
//! discriminator facet, and that facet is a front-matter key like any other.
//! [`Site`] is the difference, and it is a value rather than an omission so
//! that a run reports the documents it will not write instead of answering
//! nothing about them.
//!
//! # The empty arm has a location
//!
//! A step that reaches [`Site::Placement`] for every document it names writes
//! nothing, and a caller that filtered the placement arm out would print "0
//! documents written" with no statement of why. So the arm carries the shelf
//! that carries the kind, which is the thing a reader has to act on.
//!
//! # The third site is in no census
//!
//! An `overlay_address` step names a path into the taxonomy, and its subjects
//! are the operations of the adopter's own overlay that address that path or
//! something under it. That file sits outside the corpus root the consumer
//! declares, so no row of the census covers it and the walk above reaches none
//! of it. [`sites`] therefore takes the overlay beside the census: two readings
//! of two files, and a step names sites in exactly one of them.

use headwater_census::census::{Census, Outcome as Row};
use headwater_census::resolve::Step as Derivation;
use headwater_check::paint::{paint, ColorMode, Role};
use headwater_resolve::migration::{Application, Payload, Step, Subject};
use headwater_resolve::{Adopted, Resolution};
use headwater_yaml::json::Json;
use headwater_yaml::Span;

/// Where one document holds the value one step names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Site {
    /// The front matter of this document declares the value under `key`. A
    /// writer rewrites that key's value and nothing else.
    Front {
        path: String,
        /// The front-matter key: the facet of a `facet_value` step, and the
        /// discriminator of a `kind` step over a heterogeneous shelf.
        key: String,
    },
    /// The shelf carries the kind, so no byte of this document holds it.
    Placement { path: String, shelf: String },
    /// One operation of the adopter's overlay, addressed at or under the path
    /// the step names. A writer rewrites the address and nothing else.
    Overlay {
        /// The overlay file, as the consumer declaration writes it.
        path: String,
        /// The operation as the overlay writes it: `add.kinds.decision.facets`.
        at: String,
        /// The address alone, which is the text a rewrite replaces.
        address: String,
        /// Where the address key sits in the overlay file.
        span: Span,
    },
}

impl Site {
    pub fn path(&self) -> &str {
        match self {
            Site::Front { path, .. }
            | Site::Placement { path, .. }
            | Site::Overlay { path, .. } => path,
        }
    }

    /// What names this site apart from every other one of a run.
    ///
    /// The path is enough for a document, because a step names a document once.
    /// Two operations of one overlay are two sites in one file, and a set keyed
    /// on the path alone would count them as one.
    pub fn key(&self) -> String {
        match self {
            Site::Front { path, .. } | Site::Placement { path, .. } => path.clone(),
            Site::Overlay { path, at, .. } => format!("{path}  {at}"),
        }
    }

    /// One line a reader of a report acts on, for a site nothing writes.
    pub fn why(&self) -> Option<String> {
        match self {
            Site::Front { .. } | Site::Overlay { .. } => None,
            Site::Placement { path, shelf } => Some(format!(
                "{path} takes its kind from `{shelf}`, which is homogeneous, so the document \
                 declares the kind nowhere. The remedy is to move the file"
            )),
        }
    }
}

/// Every place in this corpus that one step of a migration payload names.
///
/// **Read off the census of the taxonomy this repository takes**, which is the
/// taxonomy the step's `from` was written against. A reading taken under the
/// candidate would ask a taxonomy that no longer declares the value which
/// documents carry it, and would answer none of them for every step.
///
/// A facet value is matched in either spelling a document may write it: one
/// scalar, or a sequence that holds it among others.
pub fn sites(step: &Step, census: &Census, overlay: &Adopted) -> Vec<Site> {
    if step.subject.addressed() {
        return addressed(step, overlay);
    }
    let mut sites: Vec<Site> = census
        .rows
        .iter()
        .filter_map(|row| match &step.subject {
            Subject::Kind => match &row.outcome {
                Row::Typed { kind, derivation } if *kind == step.from => {
                    Some(kinded(&row.path, derivation))
                }
                _ => None,
            },
            Subject::FacetValue { facet } => row
                .document
                .as_ref()
                .and_then(|document| document.facets.get(facet))
                .filter(|node| carries(&node.value, &step.from))
                .map(|_| Site::Front {
                    path: row.path.clone(),
                    key: facet.clone(),
                }),
            // `addressed` answered above, and an arm here would be a second
            // reading of one subject.
            Subject::OverlayAddress => None,
        })
        .collect();
    sites.sort();
    sites.dedup();
    sites
}

/// Every operation of the adopter's overlay that the address of one step
/// covers.
///
/// Covered means the step's `from` is a prefix of the operation's own address,
/// as addresses and never as text: a step over `kinds.play` covers
/// `kinds.play.purpose` and does not cover `kinds.playbook`. That is the
/// predicate the confluence check already runs, and a second one written here
/// would be able to disagree with the resolver about which operations meet.
fn addressed(step: &Step, overlay: &Adopted) -> Vec<Site> {
    let Ok(from) = headwater_ref::Address::parse(&step.from) else {
        // A payload whose address does not parse is refused when it is read
        // (`headwater_resolve::migration::step`), so nothing reaches here with
        // one. Answering no sites rather than panicking keeps a reader of a
        // hand-built `Step` out of an abort.
        return Vec::new();
    };
    let Adopted::Declared {
        at: file,
        operations,
    } = overlay
    else {
        return Vec::new();
    };
    let mut sites: Vec<Site> = operations
        .iter()
        .filter(|operation| from.is_prefix_of(&operation.address))
        .map(|operation| Site::Overlay {
            path: file.clone(),
            at: operation.at(),
            address: operation.address.to_string(),
            span: operation.span,
        })
        .collect();
    sites.sort();
    sites.dedup();
    sites
}

/// Which of the two shapes a typed row is, from the derivation that typed it.
///
/// The last step of the derivation before any step that gives a facet is the one that
/// produced the kind, and the three steps that produce one are the first two
/// arms below. A [`Derivation::gives_facet`] step comes after the kind and
/// decides no kind (HW-DR-0139, HW-DR-0207), so it is passed over. A derivation that reached
/// a kind and ended on neither is a state `headwater_census::resolve` does not
/// produce, and it reads here as a placement site named after no shelf rather
/// than as a document this run would silently rewrite.
fn kinded(path: &str, derivation: &headwater_census::resolve::Resolution) -> Site {
    let produced = derivation
        .steps
        .iter()
        .rev()
        .find(|step| !step.gives_facet());
    match produced {
        Some(Derivation::DiscriminatorRead { facet, .. }) => Site::Front {
            path: path.to_string(),
            key: facet.clone(),
        },
        // A shelf's `default_kind` carries the kind of a document that states
        // no discriminator, so the shelf declaration is the site, as it is for
        // a homogeneous shelf (#2104).
        Some(
            Derivation::PlacementCarriesTheKind { shelf, .. }
            | Derivation::DiscriminatorDefaulted { shelf, .. },
        ) => Site::Placement {
            path: path.to_string(),
            shelf: shelf.clone(),
        },
        Some(Derivation::ShelfMatched { shelf, .. }) => Site::Placement {
            path: path.to_string(),
            shelf: shelf.clone(),
        },
        Some(
            Derivation::Stopped(_)
            | Derivation::FolderBindsFacet { .. }
            | Derivation::RootGivesFacet { .. },
        )
        | None => Site::Placement {
            path: path.to_string(),
            shelf: "no derivation step named one".to_string(),
        },
    }
}

/// Whether one front-matter value is, or holds, the value a step names.
fn carries(value: &headwater_yaml::Value, wanted: &str) -> bool {
    match value {
        headwater_yaml::Value::Scalar(scalar) => scalar.text == wanted,
        headwater_yaml::Value::Seq(items) => items.iter().any(
            |item| matches!(&item.value, headwater_yaml::Value::Scalar(scalar) if scalar.text == wanted),
        ),
        headwater_yaml::Value::Map(_) => false,
    }
}

/// Whether the transition from the version the lock names to the version the
/// artifact publishes is one a migration payload can run.
///
/// `Ok(())` where `to` is strictly greater than `from`. `Err` carries the whole
/// sentence a caller prints, in one of two arms.
///
/// # Why this reads the lock header and asks nothing else about the lock
///
/// The lock header sits outside the digest that `headwater_lock::read`
/// verifies, so a header that already names the artifact's own version reads
/// clean and reaches payload selection. Every other field of the header is
/// already refused there: a `format` token this engine does not read, a rule
/// set it does not validate against, and a `resolved` block that does not hash
/// to the digest beside it. The version pair is the one field nothing held.
///
/// **This is not a currency check and it must not become one.** `taxonomy
/// migrate` runs in a tree where the candidate has already replaced the source
/// the lock was built from, so `taxonomy resolve --check` refuses every correct
/// run of this verb. And `taxonomy resolve` is the one command a consumer must
/// not run at that moment: it moves the lock onto the candidate and destroys
/// the record of where the consumer started. A refusal naming it would make a
/// migration unrecoverable.
/// `engine/crates/cli/tests/migration.rs::the_ordinary_upgrade_is_not_refused`
/// is what fails if anybody reaches for one.
///
/// # Why an unreadable version is not this predicate's refusal
///
/// A version that either side cannot parse is `Ok(())` here.
/// [`headwater_resolve::release::Version::read`] refuses the same strings the range
/// reader refuses, so the payload's own `covers` reports it against the range
/// it failed under, which names the file the caller has to edit. A second
/// refusal here would name neither.
pub fn transition(from: &str, to: &str) -> Result<(), String> {
    let (Ok(before), Ok(after)) = (
        headwater_resolve::release::Version::read(from),
        headwater_resolve::release::Version::read(to),
    ) else {
        return Ok(());
    };
    let order = after.precedence(&before);
    if order.is_gt() {
        return Ok(());
    }
    if order.is_eq() && after.build() != before.build() {
        return Err(format!(
            "the lock takes {from} and this artifact publishes {to}, and the two differ only in \
             build metadata. SemVer gives build metadata no order, so neither version is the \
             later one and no migration runs between them. A publisher who numbers the revisions \
             of one release with a pre-release, such as `-acme.1` and `-acme.2`, gives them an \
             order"
        ));
    }
    if order.is_eq() {
        // Names no publisher fault, and names neither `taxonomy diff` nor
        // `headwater infer`. The publisher shipped a sound artifact, a `diff`
        // over this pair reports every dimension preserved, and `infer` would
        // record adoption debt in the consumer's own lock for a break that
        // does not exist.
        return Err(format!(
            "the lock already takes {to}, which is the version this artifact publishes, so this \
             tree records no earlier version to migrate from. A migration that ran and was \
             resolved leaves the tree in this state, so a second run of the same command reads \
             it. The version this repository moved from is now recoverable from version control \
             alone"
        ));
    }
    Err(format!(
        "the lock takes {from} and this artifact publishes {to}. A migration payload runs forward \
         only, so this verb applies no transition down to a version below the one the lock names"
    ))
}

/// The version of the shape [`Plan::document`] writes.
///
/// Its own constant, and never the engine's version or the shape `taxonomy
/// diff --json` writes ([`crate::DOCUMENT`]). Two documents move on two
/// schedules, and a member added to one says nothing about the other.
pub const DOCUMENT: &str = "1.0";

/// The line above the errors of a candidate that does not resolve (#2820).
///
/// The candidate resolves with the overlay on disk, and a step of the payload
/// can rewrite an address there. So an error can name a line that `--apply`
/// corrects, and the sentence never tells a reader to correct each one.
pub const UNRESOLVED: &str = "the new version does not resolve with the declaration and the \
                              overlay of this repository as they stand before this migration. \
                              A step of the migration can correct a line that an error below names";

/// What one run of `taxonomy migrate` would write and what it leaves to an
/// author, as one value.
///
/// The report a person reads and the JSON document a program reads are both
/// written from this value, by [`Plan::render`] and [`Plan::document`]. So the
/// two cannot state two migrations: a step, a site or a count that one of them
/// names is a field here, and the other reads the same field.
///
/// It holds [`Site`]s and not the writer's moves, because this crate names no
/// writer. The binary builds its moves from [`Plan::mechanical`].
#[derive(Clone, Debug)]
pub struct Plan {
    pub package: String,
    /// The version the lock takes.
    pub from: String,
    /// The version the artifact publishes.
    pub to: String,
    /// The path of the one payload this run applies.
    pub payload: String,
    /// The steps whose source the candidate still declares, by
    /// [`Step::at`].
    ///
    /// `None` where the candidate did not resolve, so the run could not ask the
    /// question. That is not an empty list: an empty list says that no step
    /// stands, and `None` says that nobody knows.
    pub standing: Option<Vec<String>>,
    pub mechanical: Vec<Mechanical>,
    pub tasks: Vec<Task>,
    /// One sentence for each document a kind step reaches only by the shelf it
    /// is on, in the order the steps name them.
    pub placed: Vec<String>,
    /// The release digest `.headwater/taxonomy.yml` pins, which `--apply`
    /// records as `adoption.from.digest`. `None` writes no migration state.
    pub digest: Option<String>,
}

/// One step of the half the engine writes.
#[derive(Clone, Debug)]
pub struct Mechanical {
    pub at: String,
    /// The old value, which a writer replaces.
    pub from: String,
    /// The new value.
    pub to: String,
    pub stands: bool,
    /// What the step states when it reaches nothing here. `None` where it
    /// stands or reaches a site.
    pub reached: Option<&'static str>,
    /// Empty where the step stands: a site under a step this run refuses would
    /// read as a plan to write it.
    pub sites: Vec<Target>,
}

/// One site of a mechanical step, and what an overlay address becomes there.
#[derive(Clone, Debug)]
pub struct Target {
    pub site: Site,
    /// The re-addressed value, for [`Site::Overlay`] alone.
    pub becomes: Option<String>,
}

/// One step of the half an author settles.
#[derive(Clone, Debug)]
pub struct Task {
    pub at: String,
    pub sentence: String,
    pub task: String,
    pub stands: bool,
    pub reached: Option<&'static str>,
    /// The key of each site, as [`Site::key`] writes it.
    pub sites: Vec<String>,
}

impl Plan {
    /// The plan of one payload over this corpus and this overlay.
    ///
    /// `taking` and `census` are of the taxonomy the lock takes, which is the
    /// one every `from` of the payload was written against. `candidate` is the
    /// artifact's taxonomy under this repository's selection and overlays, and
    /// `None` where it did not resolve.
    ///
    /// `Err` is the one refusal a plan can meet: an overlay entry a step names
    /// and that is not addressed under the step's `from`. The step's `from` is a
    /// prefix of the address, or [`sites`] would not have named the entry, so
    /// this may be unreachable, and no case drives it for that reason. The
    /// alternative to the refusal is a rewrite of somebody's overlay into a path
    /// nobody wrote. It is a refusal and not a defect (#455), because somebody
    /// authored the entry it reads.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        package: &str,
        from: &str,
        to: &str,
        payload: &Payload,
        taking: &headwater_yaml::Mapping,
        census: &Census,
        overlay: &Adopted,
        candidate: Option<&Resolution>,
        digest: Option<&str>,
    ) -> Result<Plan, String> {
        // The source half of a step is held against two taxonomies. `taking`
        // is the one every `from` was written against, and a step whose `from`
        // it never declared is vacuous here. The candidate is the other one,
        // and a step whose `from` that still declares is a step the publisher
        // may ship and this consumer must not apply: `taxonomy publish` holds
        // the source half against the base alone, where a value only a bundle
        // declares is invisible (#194). Applying it rewrites documents into a
        // name the taxonomy they resolve against has not moved off (#388).
        let standing: Option<Vec<String>> = candidate.map(|candidate| {
            (payload.steps.iter())
                .filter(|step| {
                    headwater_resolve::migration::declares(taking, &step.subject, &step.from)
                        && crate::payload::stands(candidate, &step.subject, &step.from)
                })
                .map(Step::at)
                .collect()
        });
        let stands =
            |step: &Step| (standing.as_ref()).is_some_and(|standing| standing.contains(&step.at()));

        let mut mechanical = Vec::new();
        let mut placed = Vec::new();
        for step in &payload.steps {
            let Application::Mechanical { to: target } = &step.apply else {
                continue;
            };
            let mut planned = Mechanical {
                at: step.at(),
                from: step.from.clone(),
                to: target.clone(),
                stands: stands(step),
                reached: None,
                sites: Vec::new(),
            };
            // Ahead of `sites`, and the sites are never read. A step that did
            // not happen here has documents under it, and listing them under a
            // step this run refuses would read as a plan to write them.
            if planned.stands {
                mechanical.push(planned);
                continue;
            }
            let sites = sites(step, census, overlay);
            if sites.is_empty() {
                planned.reached = Some(step.subject.reached_nothing());
            }
            for site in sites {
                let becomes = match &site {
                    Site::Front { .. } => None,
                    Site::Placement { .. } => {
                        placed.push(site.why().expect("a placement site states one"));
                        None
                    }
                    Site::Overlay {
                        path, at, address, ..
                    } => {
                        let Some(moved) =
                            headwater_resolve::migration::readdressed(address, &step.from, target)
                        else {
                            return Err(format!(
                                "{at} in {path} is not addressed under `{}`, so this run \
                                 cannot say what it becomes",
                                step.from
                            ));
                        };
                        Some(moved)
                    }
                };
                planned.sites.push(Target { site, becomes });
            }
            mechanical.push(planned);
        }

        let tasks = (payload.steps.iter())
            .filter(|step| !step.apply.mechanical())
            .map(|step| {
                let stands = stands(step);
                let sites = match stands {
                    true => Vec::new(),
                    false => sites(step, census, overlay),
                };
                Task {
                    at: step.at(),
                    sentence: step.apply.sentence(),
                    task: (step.apply.task())
                        .expect("a judgment step carries one")
                        .to_string(),
                    stands,
                    reached: (!stands && sites.is_empty()).then(|| step.subject.reached_nothing()),
                    sites: sites.iter().map(Site::key).collect(),
                }
            })
            .collect();

        Ok(Plan {
            package: package.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            payload: payload.at.clone(),
            standing,
            mechanical,
            tasks,
            placed,
            digest: digest.map(str::to_string),
        })
    }

    /// The steps that stand, or none where the run could not tell.
    pub fn standing(&self) -> &[String] {
        self.standing.as_deref().unwrap_or_default()
    }

    /// The report a person reads, up to and not including the counts of what
    /// was or would be written, which the binary prints after it composes.
    pub fn render(&self, mode: ColorMode) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "\n{}  {}, from {} to {}\n  payload  {}\n\n",
            paint(Role::Heading, "migration", mode),
            self.package,
            self.from,
            self.to,
            paint(Role::Path, &self.payload, mode)
        ));
        // Stated rather than assumed away. A run that could not resolve the
        // candidate could not ask the question, and silence here would read as
        // an answer of none. `taxonomy diff` is the verb that measures an
        // unresolvable candidate, so the line sends a reader there.
        if self.standing.is_none() {
            out.push_str(
                "  the candidate did not resolve under this repository's overlays, so this run \
                 could not tell whether any step of this payload names a value this repository \
                 would still declare. `headwater taxonomy diff` measures that\n\n",
            );
        }

        // --- the half the engine writes -----------------------------------
        for step in &self.mechanical {
            out.push_str(&format!("  {}  becomes `{}`\n", step.at, step.to));
            if step.stands {
                out.push_str(&format!("    {}\n\n", crate::payload::STANDS));
                continue;
            }
            if let Some(reached) = step.reached {
                out.push_str(&format!("    {reached}\n"));
            }
            for target in &step.sites {
                match (&target.site, &target.becomes) {
                    (Site::Front { path, key }, _) => {
                        out.push_str(&format!("    {}  `{key}`\n", paint(Role::Path, path, mode)));
                    }
                    (Site::Placement { .. }, _) => out.push_str(&format!(
                        "    {}\n",
                        target.site.why().expect("a placement site states one")
                    )),
                    (Site::Overlay { path, at, .. }, becomes) => out.push_str(&format!(
                        "    {path}  {at}  becomes `{}`\n",
                        becomes.as_deref().unwrap_or_default()
                    )),
                }
            }
            out.push('\n');
        }
        if self.mechanical.is_empty() {
            out.push_str("  no step of this payload applies mechanically\n\n");
        }

        // --- the half an author settles -----------------------------------
        out.push_str(&format!(
            "  {} task{} for an author, and no run writes any of them\n",
            self.tasks.len(),
            plural(self.tasks.len(), "s", "")
        ));
        for task in &self.tasks {
            out.push_str(&format!("\n    {}  {}\n", task.at, task.sentence));
            out.push_str(&format!("      task  {}\n", task.task));
            if task.stands {
                out.push_str(&format!("      {}\n", crate::payload::STANDS));
                continue;
            }
            if let Some(reached) = task.reached {
                out.push_str(&format!("      {reached}\n"));
            }
            for key in &task.sites {
                out.push_str(&format!("      {key}\n"));
            }
        }
        out.push('\n');

        // --- what the lock records, and what it still does not ------------
        match &self.digest {
            Some(digest) => out.push_str(&format!(
                "  the lock records this migration on `--apply`: `adoption.from` becomes \
                 {{version: {}, digest: {digest}}} and `adoption.to` becomes {} \
                 (HW-DR-0046). The open task set, if any, is carried through unchanged\n",
                self.from, self.to
            )),
            // The remedy named hand authorship alone from #516 until #1063.
            // Until then `vendor --expect` installed the artifact and left the
            // declaration byte-identical, so the next `vendor` refused with
            // "nothing pins this artifact". It now records the digest it
            // verified where none is declared, so the remedy names it beside
            // the hand edit. `apply_with_no_pinned_digest_writes_no_migration_state`
            // performs every clause of what stands here now.
            None => out.push_str(
                "  `.headwater/taxonomy.yml` pins no digest, so this run cannot write a \
                 verifiable `adoption.from` (HW-DR-0046). Take the digest the publisher states \
                 and write it as `taxonomy.digest` in `.headwater/taxonomy.yml`, by hand or with \
                 `headwater taxonomy vendor <dir-or-location> --expect <digest>`, and a later run \
                 of this verb records the migration. Every other file below is still written on \
                 `--apply`\n",
            ),
        }
        if !self.placed.is_empty() {
            out.push_str(&format!(
                "\n  {} document{} take{} a kind this payload renames from a homogeneous shelf, \
                 so no byte of the document holds it and the remedy is a file move\n",
                self.placed.len(),
                plural(self.placed.len(), "s", ""),
                plural(self.placed.len(), "", "s")
            ));
        }
        out
    }

    /// The same plan as one JSON document, for `taxonomy migrate --json`.
    ///
    /// It takes no [`ColorMode`], so no escape byte can reach it. Every member
    /// is present on every run: a collection with nothing in it is `[]`, and a
    /// value the run did not reach is `null`. `would` is the values and files
    /// the run would write, which the dry run and `--apply` both state.
    /// `written` is the values and the paths `--apply` wrote, and `None` on the
    /// dry run.
    ///
    /// It states no unread range. The binary refuses a payload range it cannot
    /// read before any plan exists, so a member for one could only be `[]`.
    pub fn document(&self, would: (usize, usize), written: Option<(usize, &[String])>) -> Json {
        let null = || Json::Raw("null".to_string());
        let strings = |items: &[String]| {
            Json::Array(
                items
                    .iter()
                    .map(|item| Json::string(item.clone()))
                    .collect(),
            )
        };
        let reached = |reached: Option<&str>| reached.map(Json::string).unwrap_or_else(null);
        let count = |count: usize| Json::Raw(count.to_string());
        Json::object([
            ("version", Json::string(DOCUMENT)),
            ("package", Json::string(self.package.clone())),
            ("from", Json::string(self.from.clone())),
            ("to", Json::string(self.to.clone())),
            ("payload", Json::string(self.payload.clone())),
            ("applied", Json::Bool(written.is_some())),
            (
                "standing",
                match &self.standing {
                    Some(standing) => strings(standing),
                    None => null(),
                },
            ),
            (
                "mechanical",
                Json::Array(
                    (self.mechanical.iter())
                        .map(|step| {
                            Json::object([
                                ("at", Json::string(step.at.clone())),
                                ("to", Json::string(step.to.clone())),
                                ("stands", Json::Bool(step.stands)),
                                ("reached", reached(step.reached)),
                                (
                                    "sites",
                                    Json::Array(step.sites.iter().map(Target::document).collect()),
                                ),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "tasks",
                Json::Array(
                    (self.tasks.iter())
                        .map(|task| {
                            Json::object([
                                ("at", Json::string(task.at.clone())),
                                ("sentence", Json::string(task.sentence.clone())),
                                ("task", Json::string(task.task.clone())),
                                ("stands", Json::Bool(task.stands)),
                                ("reached", reached(task.reached)),
                                ("sites", strings(&task.sites)),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("placed", strings(&self.placed)),
            (
                "adoption",
                match &self.digest {
                    Some(digest) => Json::object([
                        (
                            "from",
                            Json::object([
                                ("version", Json::string(self.from.clone())),
                                ("digest", Json::string(digest.clone())),
                            ]),
                        ),
                        ("to", Json::string(self.to.clone())),
                    ]),
                    None => null(),
                },
            ),
            (
                "would_write",
                Json::object([("values", count(would.0)), ("files", count(would.1))]),
            ),
            (
                "written",
                match written {
                    Some((values, files)) => {
                        Json::object([("values", count(values)), ("files", strings(files))])
                    }
                    None => null(),
                },
            ),
        ])
    }
}

impl Target {
    fn document(&self) -> Json {
        match &self.site {
            Site::Front { path, key } => Json::object([
                ("kind", Json::string("front")),
                ("path", Json::string(path.clone())),
                ("key", Json::string(key.clone())),
            ]),
            Site::Placement { path, .. } => Json::object([
                ("kind", Json::string("placement")),
                ("path", Json::string(path.clone())),
                (
                    "why",
                    Json::string(self.site.why().expect("a placement site states one")),
                ),
            ]),
            Site::Overlay { path, at, .. } => Json::object([
                ("kind", Json::string("overlay")),
                ("path", Json::string(path.clone())),
                ("at", Json::string(at.clone())),
                (
                    "becomes",
                    Json::string(self.becomes.clone().unwrap_or_default()),
                ),
            ]),
        }
    }
}

/// One of two suffixes, by whether a count is one.
fn plural(count: usize, many: &'static str, one: &'static str) -> &'static str {
    match count {
        1 => one,
        _ => many,
    }
}

#[cfg(test)]
mod transitions {
    use super::transition;

    #[test]
    fn a_forward_transition_is_not_refused() {
        assert_eq!(transition("1.0.0", "2.0.0"), Ok(()));
        assert_eq!(transition("1.0.0", "1.0.1"), Ok(()));
        assert_eq!(transition("1.9.0", "2.0.0"), Ok(()));
    }

    #[test]
    fn the_equal_arm_blames_no_publisher_and_names_no_command_that_worsens_the_tree() {
        let why = transition("4.1.0", "4.1.0").expect_err("a pair that is not forward");
        assert!(why.contains("the lock already takes 4.1.0"), "{why}");
        assert!(
            why.contains("no earlier version to migrate from"),
            "the tree records no source side: {why}"
        );
        assert!(
            why.contains("second run of the same command"),
            "the route a consumer took to get here: {why}"
        );
        assert!(
            why.contains("version control"),
            "where the version it moved from survives: {why}"
        );
        assert!(
            !why.contains("The taxonomy model makes a major version ship one"),
            "the publisher shipped a sound artifact: {why}"
        );
        assert!(
            !why.contains("headwater infer"),
            "recording adoption debt for a break that does not exist: {why}"
        );
        assert!(
            !why.contains("taxonomy diff"),
            "a diff over this pair reports every dimension preserved: {why}"
        );
    }

    #[test]
    fn the_lesser_arm_says_a_payload_runs_forward_only() {
        let why = transition("2.0.0", "1.0.0").expect_err("a pair that is not forward");
        assert!(why.contains("the lock takes 2.0.0"), "{why}");
        assert!(why.contains("this artifact publishes 1.0.0"), "{why}");
        assert!(why.contains("runs forward only"), "{why}");
        assert!(!why.contains("headwater infer"), "{why}");
    }

    /// A version this engine cannot read is refused where the range that
    /// cannot cover it is, and not a second time here.
    #[test]
    fn an_unreadable_version_is_left_to_the_payload_reader() {
        assert_eq!(transition("1.0", "not-a-version"), Ok(()));
        assert_eq!(transition("", "2.0.0"), Ok(()));
    }

    /// Two pre-releases of one release are in order, so the migration between
    /// them runs forward and is refused down.
    #[test]
    fn two_pre_releases_of_one_release_are_in_order() {
        for (from, to) in [
            ("5.10.1-acme.1", "5.10.1-acme.2"),
            ("5.10.1-acme.9", "5.10.1-acme.10"),
            ("5.10.1-acme.1", "5.10.1"),
        ] {
            assert_eq!(transition(from, to), Ok(()), "{from} to {to}");
            let why = transition(to, from).expect_err("the same pair, down");
            assert!(why.contains("runs forward only"), "{why}");
        }
        let why = transition("5.10.1-acme.1", "5.10.1-acme.1").expect_err("one version");
        assert!(
            why.contains("the lock already takes 5.10.1-acme.1"),
            "{why}"
        );
    }

    /// Two versions that differ only in build metadata are two versions with
    /// no order, so the lock does not already take the second one.
    #[test]
    fn two_builds_of_one_version_have_no_migration_between_them() {
        for (from, to) in [
            ("5.10.1+acme.1", "5.10.1+acme.2"),
            ("5.10.1", "5.10.1+acme.2"),
            ("5.10.1-a+acme.1", "5.10.1-a"),
        ] {
            let why = transition(from, to).expect_err("neither is later");
            assert!(why.contains("differ only in build metadata"), "{why}");
            assert!(!why.contains("the lock already takes"), "{why}");
        }
        let why = transition("5.10.1+a", "5.10.1+a").expect_err("one version");
        assert!(why.contains("the lock already takes 5.10.1+a"), "{why}");
    }

    /// The ordering is by precedence and never over the text. `10`
    /// sorts above `9` as a number and below it as a string.
    #[test]
    fn the_ordering_is_numeric_and_not_lexical() {
        assert_eq!(transition("9.0.0", "10.0.0"), Ok(()));
        assert!(transition("10.0.0", "9.0.0").is_err());
    }
}

#[cfg(test)]
mod sites {
    use super::{kinded, Derivation, Site};
    use headwater_census::resolve::{Outcome, Resolution};

    /// A shelf's `default_kind` carries the kind of a document that states no
    /// discriminator, so a migration that renames the kind rewrites the shelf
    /// and no byte of the document (#2104).
    #[test]
    fn a_defaulted_kind_is_carried_by_the_shelf_that_declares_the_default() {
        let derivation = Resolution {
            outcome: Outcome::Typed("note".to_string()),
            steps: vec![
                Derivation::ShelfMatched {
                    shelf: "notes".to_string(),
                    pattern: "docs/notes/**".to_string(),
                    beaten: Vec::new(),
                },
                Derivation::DiscriminatorDefaulted {
                    shelf: "notes".to_string(),
                    facet: "note_type".to_string(),
                    kind: "note".to_string(),
                },
            ],
            span: None,
        };
        assert_eq!(
            kinded("docs/notes/plain.md", &derivation),
            Site::Placement {
                path: "docs/notes/plain.md".to_string(),
                shelf: "notes".to_string(),
            }
        );
    }

    /// A step that gives a facet comes after the step that produced the kind and
    /// decides no kind (HW-DR-0139), so a kind read from the front matter is
    /// still rewritten at its front-matter key.
    #[test]
    fn a_folder_binding_after_the_kind_leaves_the_kind_site_alone() {
        let derivation = Resolution {
            outcome: Outcome::Typed("contract".to_string()),
            steps: vec![
                Derivation::ShelfMatched {
                    shelf: "contracts".to_string(),
                    pattern: "docs/{context}/contracts/**".to_string(),
                    beaten: Vec::new(),
                },
                Derivation::DiscriminatorRead {
                    shelf: "contracts".to_string(),
                    facet: "doc_type".to_string(),
                    value: "contract".to_string(),
                },
                Derivation::FolderBindsFacet {
                    shelf: "contracts".to_string(),
                    facet: "context".to_string(),
                    value: "billing".to_string(),
                    stated: None,
                    overridable: false,
                },
                // The corpus root gives a facet after the folders, and it
                // decides no kind either (HW-DR-0207).
                Derivation::RootGivesFacet {
                    root: "docs".to_string(),
                    facet: "service".to_string(),
                    value: "planner".to_string(),
                    stated: None,
                },
            ],
            span: None,
        };
        assert_eq!(
            kinded("docs/billing/contracts/a.md", &derivation),
            Site::Front {
                path: "docs/billing/contracts/a.md".to_string(),
                key: "doc_type".to_string(),
            }
        );
    }
}
