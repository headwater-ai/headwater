// SPDX-License-Identifier: Apache-2.0
//! One organization taxonomy, published once by a hub and pinned by three
//! consumers, with no composer between them.
//!
//! # What this target proves
//!
//! An adopter runs a hub repository that holds the organization's taxonomy and
//! several repositories that use it. Today they keep a composer: a script that
//! copies the hub's declarations into each repository's overlay, rewrites the
//! namespace, moves folders and writes one exclusion for each vendored hub page.
//! The goal of the shared-taxonomy epic is that the adopter can delete that
//! script. This target is the proof, and it is what a verifier runs.
//!
//! The hub publishes an assembly over `headwater/standard` with
//! `taxonomy publish --assembly`. Each consumer pins the flattened package by
//! version and digest and writes one overlay that holds only its namespace, the
//! values of the `domain` facet and at most one kind of its own. Each consumer
//! passes `check --strict`, and a second hub release moves the pin (the version
//! line and the digest line) and no other line of any consumer.
//!
//! # Live cases and waiting cases
//!
//! The `L` cases passed before any workstream of the epic landed. The `I`
//! cases and `D` hold what each workstream added:
//!
//! - WS1, the hub layer: an assembly overlay that may add, override and remove
//!   (HW-DR-0145, which amends HW-DR-0053).
//! - WS2, `{namespace}` and `{namespace_lower}` in a shelf path and a layout.
//! - WS3, a shelf path that opens with `{root}` is read from the corpus root
//!   (HW-DR-0146).
//! - WS2b, `headwater new` into a shelf whose `{domain}` folder is not the
//!   last segment (#2358), which I2 runs.
//!
//! No case waits now. A case that fails once its workstream has merged is a
//! defect in that workstream, and the assertion is not loosened.
//!
//! `D` also runs the blocks of the how-to
//! `docs/how-to/share-one-organization-taxonomy-across-repositories-without-a-composer.md`
//! as they are written, so that the guide and this target cannot drift apart.
//!
//! # Where the hub's recipe lives
//!
//! The hub here writes its recipe into its copy of upstream's vendored
//! artifact, the form the how-to shows. #2355 (WS1b) also lets the recipe live
//! in the hub's own directory and pin upstream by `from.digest`, and
//! `tests/hub_recipe.rs` holds that form. All of the knowledge of where the
//! recipe lives is in one function, [`Hub::recipe`], so a move to the other
//! form changes one function here.

use headwater_resolve::{assembly, flatten, package, release};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch directory that removes itself, keyed on the process and the case,
/// because cargo runs the cases of one target as threads of one process.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-shared-taxonomy-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        Scratch(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the fixture file is written");
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()))
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the copy target is made");
    for entry in std::fs::read_dir(from).expect("the copy source reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry has a type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("the file copies");
        }
    }
}

/// One run of the built binary, the two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

fn run(root: &Path, arguments: &[&str]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

impl Ran {
    /// Panic with both streams unless the run exited 0.
    fn ok(self, what: &str) -> Ran {
        assert_eq!(
            self.code,
            Some(0),
            "{what} did not exit 0\n{}\n{}",
            self.err,
            self.out
        );
        self
    }

    /// The counts of the census block of a text report. The first line,
    /// `N files under the corpus root`, is keyed `files`, and each line after it,
    /// `N <label>`, is keyed by its label (`excluded`, `untyped`, ...). A count
    /// the report does not print is absent, which [`Ran::count`] reads as 0.
    fn census(&self) -> BTreeMap<String, usize> {
        let mut lines = self
            .out
            .lines()
            .skip_while(|line| line.trim_end() != "census")
            .skip(1);
        let mut counts = BTreeMap::new();
        for line in lines.by_ref() {
            let line = line.trim();
            if line.is_empty() {
                break;
            }
            let Some((number, label)) = line.split_once(' ') else {
                continue;
            };
            let Ok(number) = number.parse::<usize>() else {
                continue;
            };
            let label = if label == "files under the corpus root" {
                "files"
            } else {
                label
            };
            counts.insert(label.to_owned(), number);
        }
        assert!(
            counts.contains_key("files"),
            "the report has no census block\n{}",
            self.out
        );
        counts
    }

    fn count(&self, label: &str) -> usize {
        self.census().get(label).copied().unwrap_or(0)
    }

    /// The `exclusions` part of the census: each pattern and the number of files
    /// it excluded, in the order the report prints them.
    fn exclusions(&self) -> Vec<(usize, String)> {
        self.out
            .lines()
            .skip_while(|line| line.trim() != "exclusions")
            .skip(1)
            .take_while(|line| !line.trim().is_empty())
            .filter_map(|line| {
                let (number, pattern) = line.trim().split_once(' ')?;
                let pattern = pattern.strip_prefix('`')?.strip_suffix('`')?;
                Some((number.parse().ok()?, pattern.to_owned()))
            })
            .collect()
    }
}

/// The package the hub publishes, and the recipe name it publishes it under.
const HUB_PACKAGE: &str = "acme/hub";
const HUB_ASSEMBLY: &str = "acme";

/// The starter's selection, which is the selection this repository runs on its
/// own corpus. The hub reselects nothing: its changes are in its overlay.
const HUB_BUNDLES: &str = "[design-spec, evidence-and-obligation, decision-record]";

/// The hub repository: upstream's vendored artifact, the hub's recipe and its
/// overlay, and every release it has published.
struct Hub {
    scratch: Scratch,
    overlay: Option<String>,
}

/// One published hub release: where `--out` wrote it, and the pin a consumer
/// writes for it.
struct Release {
    out: PathBuf,
    version: String,
    digest: String,
}

impl Hub {
    /// A hub that has vendored `headwater/standard` as this repository ships it
    /// and has written no overlay yet.
    fn new(label: &str) -> Hub {
        let scratch = Scratch::new(&format!("hub-{label}"));
        copy(
            &repository().join(".headwater/packages/headwater-standard"),
            &scratch.path().join("upstream/headwater-standard"),
        );
        Hub {
            scratch,
            overlay: None,
        }
    }

    fn at(&self) -> &Path {
        self.scratch.path()
    }

    fn upstream(&self) -> PathBuf {
        self.at().join("upstream/headwater-standard")
    }

    /// The `package@version` pin of the vendored upstream, read from its
    /// manifest so that a bump of the shipped package moves this target with it.
    fn upstream_pin(&self) -> String {
        let manifest = read(&self.upstream().join("package.yml"));
        let version = manifest
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .expect("the upstream manifest declares a version");
        let name = manifest
            .lines()
            .find_map(|line| line.strip_prefix("package: "))
            .expect("the upstream manifest declares a package");
        format!("{}@{}", name.trim(), version.trim())
    }

    /// Write the hub's overlay. The next [`Hub::recipe`] names it.
    fn overlay(&mut self, text: &str) {
        self.overlay = Some(text.to_owned());
    }

    /// Write the recipe for `version` and the overlay if there is one, and
    /// return the directory `publish --from` reads. This is the one function
    /// that knows where a recipe lives: under `contents.assemblies` of the
    /// vendored upstream copy, the form the how-to shows.
    fn recipe(&self, version: &str) -> PathBuf {
        let from = self.upstream();
        let directory = from.join("assemblies").join(HUB_ASSEMBLY);
        let overlay_line = match &self.overlay {
            Some(text) => {
                write(&directory.join("overlay.yml"), text);
                "overlay: overlay.yml\n"
            }
            None => {
                let _ = std::fs::remove_file(directory.join("overlay.yml"));
                ""
            }
        };
        write(
            &directory.join("assembly.yml"),
            &format!(
                "assembly: {HUB_ASSEMBLY}\npackage: {HUB_PACKAGE}\nversion: {version}\nfrom:\n  package: {}\n  bundles: {HUB_BUNDLES}\n{overlay_line}",
                self.upstream_pin()
            ),
        );
        from
    }

    /// Publish `version` and return the run, whatever its exit status.
    fn publish(&self, version: &str) -> (Ran, PathBuf) {
        let from = self.recipe(version);
        let out = self.at().join(format!("release-{version}"));
        let _ = std::fs::remove_dir_all(&out);
        let ran = run(
            self.at(),
            &[
                "taxonomy",
                "publish",
                "--assembly",
                HUB_ASSEMBLY,
                "--from",
                from.to_str().expect("the hub path is UTF-8"),
                "--out",
                out.to_str().expect("the hub path is UTF-8"),
            ],
        );
        (ran, out)
    }

    /// Publish `version`, which must succeed, and read its release record.
    fn release(&self, version: &str) -> Release {
        let (ran, out) = self.publish(version);
        let ran = ran.ok(&format!("the hub's publish of {version}"));
        assert!(
            ran.out
                .contains(&format!("published {HUB_PACKAGE} {version}")),
            "{ran:#?}"
        );
        let record =
            release::read(&read(&out.join("release.yml"))).expect("the release record reads");
        assert_eq!(
            record.version, version,
            "the release record names another version"
        );
        Release {
            out,
            version: version.to_owned(),
            digest: record.digest,
        }
    }

    /// Compare the flattened artifact of `release` with a fresh resolution of
    /// the recipe: "the flattened artifact equals a fresh resolution of the
    /// recipe" (HW-DR-0053, `docs/spec/distribution-and-federation.md`).
    fn equivalent(&self, release: &Release) -> bool {
        let from = self.upstream();
        let manifest = package::manifest_at(&from).expect("the upstream manifest reads");
        let recipe = assembly::read(self.at(), &from, &manifest, HUB_ASSEMBLY)
            .expect("the hub recipe reads");
        let resolution = assembly::resolve(self.at(), &from, &manifest, &recipe)
            .expect("the hub recipe resolves");
        let flattened = flatten::Flattened {
            manifest: package::manifest_at(&release.out).expect("the release manifest reads"),
            taxonomy: read(&release.out.join("taxonomy.yml")),
            assets: Vec::new(),
            dropped: Vec::new(),
        };
        flatten::equivalent(&resolution, &flattened, &recipe)
    }
}

/// Where the hub puts its decision records.
#[derive(Clone, Copy)]
enum Decisions {
    /// `headwater/standard`'s own decision shelf, unchanged. The cases that do
    /// not wait on WS2 use it.
    Upstream,
    /// The adopter's shelf, written once for every consumer with
    /// `{namespace_lower}` (WS2), under one directory per `domain` value.
    Namespaced,
}

/// Where an overlay is written and where its shelves are read from.
///
/// The hub layer of a recipe applies over the source package, where
/// `facets.status.values` is still the reference
/// `$vocabularies.lifecycle_state`. So a new state goes into the vocabulary
/// alone, and the reference carries it into the facet: an `add_to` on the facet
/// is refused there, because it is not a list yet. An adopter overlay applies
/// over a flattened release, where the reference is already a list, so a new
/// state goes into the facet as well.
#[derive(Clone, Copy)]
enum Layer {
    /// The hub layer, with every shelf the hub declares or moves opening with
    /// `{root}` (WS3, HW-DR-0146), so that each consumer reads it from its own
    /// corpus root. The monorepo cases and D use it.
    Hub,
    /// The hub layer, with its shelves written from the repository root under
    /// `docs/`. The cases whose consumer's root is `docs` use it, so that each
    /// holds its own workstream and not WS3 as well.
    HubFromTheRepositoryRoot,
    /// An adopter overlay, with its shelves written from the repository root.
    /// L5 uses it, so that L5 holds the overlay's content and needs no
    /// workstream of the epic.
    Adopter,
}

/// The hub overlay in the adopter's shape: two kinds of its own with their
/// shelves and identifier schemes, the facet `domain`, two lifecycle states and
/// their transitions, one overridden lifecycle state, the sections of one base
/// kind overridden, one `remove` and one `remove_from`. It declares no
/// `namespace`, because a published source declares none (HW-DR-0025).
///
/// Under [`Layer::Hub`] the hub moves `headwater/standard`'s decision shelf to
/// `{root}` as well, because the standard writes it from the repository root
/// (`docs/decisions/**`).
fn hub_overlay(decisions: Decisions, layer: Layer) -> String {
    let status_values = match layer {
        Layer::Hub | Layer::HubFromTheRepositoryRoot => "",
        Layer::Adopter => "  facets.status.values:\n    - {value: proposed}\n    - {value: accepted, role: live}\n",
    };
    let rooted = matches!(layer, Layer::Hub);
    let shelf = |name: &str| {
        if rooted {
            format!("\"{{root}}/{name}/**\"")
        } else {
            format!("docs/{name}/**")
        }
    };
    let (proposals, runbooks) = (shelf("proposals"), shelf("runbooks"));
    let base = if rooted { "{root}" } else { "docs" };
    let (decision_override, decision_add_to) = match decisions {
        Decisions::Upstream if rooted => (
            "  shelves.decisions.path: \"{root}/decisions/**\"\n".to_owned(),
            "",
        ),
        Decisions::Upstream => (String::new(), ""),
        Decisions::Namespaced => (
            format!("  shelves.decisions.path: \"{base}/design/{{domain}}/{{namespace_lower}}-*.md\"\n  shelves.decisions.layout: \"{{namespace_lower}}-{{seq:04d}}-{{slug}}.md\"\n"),
            "  kinds.decision.facets.require: [domain]\n",
        ),
    };
    format!(
        "add:
  facets.domain:
    type: string
    values: [shared]
    required: false
    volatility: stable
    guidance:
      shared: the document belongs to no one team and every team reads it
  facets.status.guidance.proposed: a team asked for a ruling, and nobody may build on it yet
  facets.status.guidance.accepted: the ruling is yes, and the work it names may start
  kinds.proposal:
    is_a: governed_document
    purpose: rationale
    write_when: a change needs a ruling before anybody builds it
    voice: declarative
    lifecycle: standard
    identifier: {{scheme: proposal_id}}
    facets: {{require: [title, domain]}}
    sections: {{require: [Problem, Proposal]}}
  kinds.runbook:
    is_a: governed_document
    purpose: behavior
    write_when: an operator needs the steps that run a service
    voice: narrative
    lifecycle: standard
    identifier: {{scheme: runbook_id}}
    facets: {{require: [title]}}
    sections: {{require: [Steps]}}
  shelves.proposals:
    title: Proposals
    path: {proposals}
    homogeneous: true
    kind: proposal
    layout: \"{{slug}}.md\"
  shelves.runbooks:
    title: Runbooks
    path: {runbooks}
    homogeneous: true
    kind: runbook
    layout: \"{{slug}}.md\"
  identifier_schemes.proposal_id: {{pattern: \"{{namespace}}-PROPOSAL-{{slug}}\", allocation: minted-once}}
  identifier_schemes.runbook_id: {{pattern: \"{{namespace}}-RUNBOOK-{{slug}}\", allocation: minted-once}}
  regimes.lifecycle.standard.transitions.proposed: [accepted, deprecated]
  regimes.lifecycle.standard.transitions.accepted: [current, deprecated]
add_to:
{decision_add_to}  vocabularies.lifecycle_state:
    - {{value: proposed}}
    - {{value: accepted, role: live}}
{status_values}override:
{decision_override}  regimes.lifecycle.standard.transitions.draft: [proposed, current, deprecated]
  kinds.decision.sections.require: [Context, Options, Decision, Consequences]
remove:
  - obligations.OB-DR-3
remove_from:
  regimes.voice.declarative.forbid: [phased_rollout]
"
    )
}

/// The consumer overlays, as an adopter writes them: a namespace, the values of
/// `domain` with the guidance each value needs, and, in the small repository
/// alone, one kind of its own with its one shelf.
const SMALL_OVERLAY: &str = "namespace: ACME
add:
  facets.domain.guidance.billing: the document belongs to the billing team
  kinds.incident:
    is_a: governed_document
    purpose: evidence
    write_when: a service failed and the team owes a record of what happened
    voice: narrative
    lifecycle: standard
    facets: {require: [title]}
    sections: {require: [Timeline]}
  shelves.incidents:
    title: Incidents
    path: docs/incidents/**
    homogeneous: true
    kind: incident
    layout: \"{slug}.md\"
add_to:
  facets.domain.values: [billing]
";

const PLANNER_OVERLAY: &str = "namespace: PLAN
add:
  facets.domain.guidance.planner: the document belongs to the planner team
add_to:
  facets.domain.values: [planner]
";

const ENGINEERING_OVERLAY: &str = "namespace: BETA
add:
  facets.domain.guidance.engineering: the document belongs to the engineering team
add_to:
  facets.domain.values: [engineering]
";

/// The top-level keys a consumer overlay may hold.
const OVERLAY_KEYS: &[&str] = &["namespace", "add", "add_to", "override"];

/// The addresses a consumer may `override`. The adopter's repositories own a
/// review window, and this hub declares no review-window leaf, so the list is
/// empty: a consumer override of any leaf here is a declaration the hub should
/// own. When the hub declares one, its address goes here and nowhere else.
const CONSUMER_OVERRIDES: &[&str] = &[];

/// Hold a consumer overlay to what an adopter writes and nothing more: its
/// namespace, `add_to` only on `facets.domain.values`, `add` only of a guidance
/// line for a `domain` value and at most one kind with its one shelf, and no
/// `override` outside [`CONSUMER_OVERRIDES`]. `declared` says that the
/// declaration states the namespace, and then the overlay holds none. It reads the file line by line,
/// which is enough for the overlays this target writes and makes no claim about
/// YAML in general.
fn assert_consumer_overlay(name: &str, text: &str, declared: bool) {
    let mut block = "";
    let mut kinds = 0;
    let mut shelves = 0;
    let mut namespace = false;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') {
            let key = line.split(':').next().expect("a line has a key");
            block = OVERLAY_KEYS
                .iter()
                .find(|allowed| **allowed == key)
                .unwrap_or_else(|| {
                    panic!("{name}: `{key}` is not a key a consumer overlay holds\n{text}")
                });
            namespace |= key == "namespace";
            continue;
        }
        let Some(entry) = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))
        else {
            continue;
        };
        let address = entry.split(':').next().expect("an entry has an address");
        match block {
            "add" if address.starts_with("facets.domain.guidance.") => {}
            "add" if address.starts_with("kinds.") => kinds += 1,
            "add" if address.starts_with("shelves.") => shelves += 1,
            "add_to" if address == "facets.domain.values" => {}
            "override" if CONSUMER_OVERRIDES.contains(&address) => {}
            _ => panic!("{name}: `{block}: {address}` is a declaration the hub owns\n{text}"),
        }
    }
    assert!(
        namespace != declared,
        "{name}: the overlay and the declaration name the namespace {} times\n{text}",
        u8::from(namespace) + u8::from(declared)
    );
    assert!(
        kinds <= 1,
        "{name} adds {kinds} kinds, and a consumer adds at most one\n{text}"
    );
    assert!(
        shelves <= kinds,
        "{name} adds a shelf for no kind of its own\n{text}"
    );
}

/// A path that reaches every team's folder with a wildcard: the workaround a
/// shelf read from the repository root forces on a hub (`docs/*/proposals/**`).
const WILDCARD_FOLDER: &str = "docs/*/";

/// The pages the hub publishes for people to read, vendored into each consumer
/// under `<root>/org/`. One `corpus.exclude` glob covers all of them.
const HUB_PAGES: &[&str] = &["org/a/one.md", "org/b/two.md", "org/three.md"];

/// A repository that pins the hub's flattened package and writes one overlay.
struct Consumer {
    scratch: Scratch,
    root: String,
    namespace: String,
    domain: String,
}

impl Consumer {
    fn new(label: &str, root: &str, release: &Release, overlay: &str) -> Consumer {
        Consumer::declaring(label, root, release, overlay, None)
    }

    /// A consumer whose declaration states the namespace, under `corpus:`, when
    /// `declared` names one (HW-DR-0185).
    fn declaring(
        label: &str,
        root: &str,
        release: &Release,
        overlay: &str,
        declared: Option<&str>,
    ) -> Consumer {
        let scratch = Scratch::new(&format!("consumer-{label}"));
        let line = declared
            .map(|namespace| format!("  namespace: {namespace}\n"))
            .unwrap_or_default();
        let namespace = declared
            .or_else(|| {
                overlay
                    .lines()
                    .find_map(|line| line.strip_prefix("namespace: "))
            })
            .unwrap_or("")
            .trim()
            .to_owned();
        let domain = overlay
            .lines()
            .find_map(|line| line.trim().strip_prefix("facets.domain.values: ["))
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap_or("shared")
            .to_owned();
        let consumer = Consumer {
            scratch,
            root: root.to_owned(),
            namespace,
            domain,
        };
        write(
            &consumer.declaration(),
            &format!(
                "taxonomy:\n  package: {HUB_PACKAGE}\n  version: {}\n  digest: {}\n  overlay: .headwater/overlay.yml\ncorpus:\n{line}  root: {root}\n  exclude:\n    - path: {root}/org/**\n      reason: the hub's pages, vendored for reading; the hub's own corpus governs them\n",
                release.version, release.digest
            ),
        );
        write(&consumer.at().join(".headwater/overlay.yml"), overlay);
        for page in HUB_PAGES {
            write(
                &consumer.at().join(root).join(page),
                "# A page of the hub\n",
            );
        }
        consumer
    }

    /// A small repository whose whole tree is one corpus under `docs`.
    fn small(label: &str, release: &Release, overlay: &str) -> Consumer {
        Consumer::new(label, "docs", release, overlay)
    }

    /// A monorepo with `.headwater/` at the repository root, a corpus under
    /// `docs/planner`, other teams' pages beside it and code under `servers/`.
    /// R8: a corpus whose code is outside its folder is declared at the
    /// repository root with `corpus.root`.
    fn planner(label: &str, release: &Release, overlay: &str) -> Consumer {
        Consumer::planner_declaring(label, release, overlay, None)
    }

    /// The same monorepo, with the namespace in the declaration.
    fn planner_declaring(
        label: &str,
        release: &Release,
        overlay: &str,
        declared: Option<&str>,
    ) -> Consumer {
        let consumer = Consumer::declaring(label, "docs/planner", release, overlay, declared);
        for page in ["docs/other/a.md", "docs/other/b.md", "docs/other/c.md"] {
            write(&consumer.at().join(page), "# A page of another team\n");
        }
        write(&consumer.at().join("servers/x/A.java"), "class A {}\n");
        consumer
    }

    /// A monorepo whose corpus is under `doc/engineering`, which no
    /// `docs/*/...` wildcard reaches.
    fn engineering(label: &str, release: &Release, overlay: &str) -> Consumer {
        Consumer::new(label, "doc/engineering", release, overlay)
    }

    fn at(&self) -> &Path {
        self.scratch.path()
    }

    fn declaration(&self) -> PathBuf {
        self.at().join(".headwater/taxonomy.yml")
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        run(self.at(), arguments)
    }

    /// Write the pin of `release`: the `version:` line and the `digest:` line of
    /// the declaration, each replaced in place.
    fn pin(&self, release: &Release) {
        let text = read(&self.declaration());
        let pinned: Vec<String> = text
            .lines()
            .map(|line| {
                if line.starts_with("  version: ") {
                    format!("  version: {}", release.version)
                } else if line.starts_with("  digest: ") {
                    format!("  digest: {}", release.digest)
                } else {
                    line.to_owned()
                }
            })
            .collect();
        write(&self.declaration(), &(pinned.join("\n") + "\n"));
    }

    fn vendor(&self, release: &Release) -> Ran {
        self.run(&[
            "taxonomy",
            "vendor",
            release.out.to_str().expect("the release path is UTF-8"),
        ])
    }

    fn resolve(&self) -> Ran {
        self.run(&["taxonomy", "resolve"])
    }

    fn strict(&self) -> Ran {
        self.run(&["check", "--strict", "--no-cache"])
    }

    /// Vendor and resolve the release the declaration pins.
    fn install(&self, release: &Release) {
        self.vendor(release).ok("vendor");
        self.resolve().ok("resolve");
    }

    /// The upgrade step an adopter follows for a new hub release: write the new
    /// pin, vendor it, resolve.
    fn upgrade(&self, release: &Release) {
        self.pin(release);
        self.install(release);
    }

    /// The files a person edits by hand, each with its text.
    fn hand_edited(&self) -> Vec<(&'static str, String)> {
        [".headwater/taxonomy.yml", ".headwater/overlay.yml"]
            .into_iter()
            .map(|path| (path, read(&self.at().join(path))))
            .collect()
    }

    /// Drop the one exclusion from the declaration.
    fn without_exclusion(&self) {
        let text = read(&self.declaration());
        let (kept, _) = text
            .split_once("  exclude:\n")
            .expect("the declaration has an exclusion");
        write(&self.declaration(), kept);
    }

    fn lock(&self) -> headwater_yaml::Value {
        load(
            &read(&self.at().join(".headwater/taxonomy.lock")),
            "the lock",
        )
    }

    /// Plant one document of each hub kind under the corpus root, each with its
    /// claim, and return the repository paths. In the planner, the decision
    /// governs `servers/x/A.java`, which is outside the corpus root.
    fn plant(&self, decisions: Decisions) -> Vec<String> {
        let root = &self.root;
        let ns = &self.namespace;
        let lower = ns.to_lowercase();
        let domain = &self.domain;
        let stamp = "status: current\nstatus_since: 2026-12-08\nlast_verified: 2026-12-08\n";
        let governs = if root == "docs/planner" {
            "provenance:\n  warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\nrelations:\n  governs:\n    - servers/x/A.java\n"
        } else {
            ""
        };
        let decision = match decisions {
            Decisions::Upstream => format!("{root}/decisions/0001-pick-a-queue.md"),
            Decisions::Namespaced => {
                format!("{root}/design/{domain}/{lower}-0001-pick-a-queue.md")
            }
        };
        let documents = [
            (
                format!("{root}/proposals/move-the-queue.md"),
                "proposal_id",
                format!("{ns}-PROPOSAL-move-the-queue"),
                format!("title: Move the queue\nsummary: We move the queue.\ndomain: {domain}\n{stamp}"),
                "# Move the queue\n\n## Problem\n\nIt is slow.\n\n## Proposal\n\nMove it.\n",
            ),
            (
                format!("{root}/runbooks/restart-the-queue.md"),
                "runbook_id",
                format!("{ns}-RUNBOOK-restart-the-queue"),
                format!("title: Restart the queue\nsummary: How to restart the queue.\n{stamp}"),
                "# Restart the queue\n\n## Steps\n\nStop it, then start it.\n",
            ),
            (
                decision,
                "decision_id",
                format!("{ns}-DR-0001"),
                format!("title: Pick a queue\nsummary: We pick one queue.\n{stamp}{governs}"),
                "# Pick a queue\n\n## Context\n\nTwo queues.\n\n## Options\n\nOne or two.\n\n## Decision\n\nOne.\n\n## Consequences\n\nLess to run.\n",
            ),
        ];
        documents
            .into_iter()
            .map(|(path, scheme, id, front, body)| {
                write(
                    &self.at().join(&path),
                    &format!("---\nid: {id}\n{front}---\n\n{body}"),
                );
                write(
                    &self.at().join(".headwater/ids").join(scheme).join(&id),
                    &format!("{path}\n"),
                );
                path
            })
            .collect()
    }
}

fn load(source: &str, what: &str) -> headwater_yaml::Value {
    headwater_yaml::load(source)
        .unwrap_or_else(|errors| panic!("{what} loads: {}", headwater_yaml::error::render(&errors)))
        .value
}

/// The value at a path of mapping keys.
fn at<'a>(value: &'a headwater_yaml::Value, path: &[&str]) -> Option<&'a headwater_yaml::Value> {
    path.iter().try_fold(value, |value, key| {
        value.as_map()?.get(key).map(|spanned| &spanned.value)
    })
}

/// The scalars of a sequence, or the `value` of each mapping in it.
fn items(value: Option<&headwater_yaml::Value>) -> Vec<String> {
    value
        .and_then(headwater_yaml::Value::as_seq)
        .unwrap_or_default()
        .iter()
        .filter_map(|item| match &item.value {
            headwater_yaml::Value::Scalar(scalar) => Some(scalar.text.clone()),
            mapping => text(at(mapping, &["value"])),
        })
        .collect()
}

fn text(value: Option<&headwater_yaml::Value>) -> Option<String> {
    value
        .and_then(headwater_yaml::Value::as_scalar)
        .map(|scalar| scalar.text.clone())
}

/// The keys of a mapping.
fn keys(value: Option<&headwater_yaml::Value>) -> Vec<String> {
    value
        .and_then(headwater_yaml::Value::as_map)
        .map(|map| map.iter().map(|entry| entry.key.value.clone()).collect())
        .unwrap_or_default()
}

/// The flattened taxonomy of a release.
fn flattened(release: &Release) -> headwater_yaml::Value {
    load(
        &read(&release.out.join("taxonomy.yml")),
        "the flattened taxonomy",
    )
}

/// The lines that differ between two texts of one line count.
fn changed_lines(before: &str, after: &str) -> Vec<(String, String)> {
    let before: Vec<&str> = before.lines().collect();
    let after: Vec<&str> = after.lines().collect();
    assert_eq!(
        before.len(),
        after.len(),
        "the line count moved\nbefore:\n{}\nafter:\n{}",
        before.join("\n"),
        after.join("\n")
    );
    before
        .iter()
        .zip(&after)
        .filter(|(was, is)| was != is)
        .map(|(was, is)| ((*was).to_owned(), (*is).to_owned()))
        .collect()
}

/// Every file under a directory, by its path relative to the directory, with
/// its bytes.
fn tree(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, at: &Path, into: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                walk(base, &path, into);
            } else {
                let relative = path
                    .strip_prefix(base)
                    .expect("under the base")
                    .to_path_buf();
                into.insert(relative, std::fs::read(&path).expect("the file reads"));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(directory, directory, &mut files);
    files
}

/// Assert that a release-to-release upgrade moved exactly the pin: the
/// `version:` line and the `digest:` line of the declaration, to the new
/// release's values, and no line of the overlay.
fn assert_only_the_pin_moved(
    name: &str,
    before: &[(&'static str, String)],
    after: &[(&'static str, String)],
    release: &Release,
) {
    for ((path, was), (_, is)) in before.iter().zip(after) {
        let moved = changed_lines(was, is);
        // The two pin lines in the order they sort, so that a declaration that
        // writes `digest:` above `version:` is held to the same two lines.
        let mut expected: Vec<String> = if *path == ".headwater/taxonomy.yml" {
            vec![
                format!("  digest: {}", release.digest),
                format!("  version: {}", release.version),
            ]
        } else {
            Vec::new()
        };
        expected.sort();
        let mut landed: Vec<String> = moved.iter().map(|(_, is)| is.clone()).collect();
        landed.sort();
        assert_eq!(
            landed, expected,
            "{name}: the upgrade moved other lines of {path}: {moved:?}"
        );
    }
}

/// A consumer passes the gate and every document under its root is typed: no
/// untyped file, the hub's pages excluded by one glob, and each planted
/// document counted as typed.
fn assert_types_every_document(name: &str, consumer: &Consumer, planted: &[String]) {
    let strict = consumer.strict();
    assert_eq!(
        strict.code,
        Some(0),
        "{name} fails `check --strict`: {strict:#?}"
    );
    assert_eq!(
        strict.count("untyped"),
        0,
        "{name} has untyped files\n{}",
        strict.out
    );
    assert_eq!(
        strict.count("typed"),
        planted.len(),
        "{name} types another number of files than it planted: {planted:?}\n{}",
        strict.out
    );
    assert_eq!(
        strict.count("excluded"),
        HUB_PAGES.len(),
        "{name}\n{}",
        strict.out
    );
    assert_eq!(
        strict.count("files"),
        planted.len() + HUB_PAGES.len(),
        "{name} counts files outside its corpus root\n{}",
        strict.out
    );
    assert_eq!(
        strict.exclusions(),
        vec![(HUB_PAGES.len(), format!("{}/org/**", consumer.root))],
        "{name}: one glob excludes every hub page\n{}",
        strict.out
    );
}

/// No shelf path of the flattened artifact and no line of a consumer's
/// hand-edited files reaches team folders with a wildcard.
fn assert_no_wildcard_folder(release: &Release, consumers: &[&Consumer]) {
    let taxonomy = flattened(release);
    for shelf in keys(at(&taxonomy, &["shelves"])) {
        let path = text(at(&taxonomy, &["shelves", &shelf, "path"])).unwrap_or_default();
        assert!(
            !path.contains(WILDCARD_FOLDER),
            "the hub's shelf `{shelf}` reaches team folders with a wildcard: {path}"
        );
    }
    for consumer in consumers {
        for (path, content) in consumer.hand_edited() {
            assert!(
                !content.contains(WILDCARD_FOLDER),
                "{} of {} writes a wildcard folder\n{content}",
                path,
                consumer.root
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Live cases: these pass on the engine as it is.
// ---------------------------------------------------------------------------

/// L1. The hub's loop and the smallest consumer. The hub publishes its recipe
/// over the vendored standard as a flattened package, and a consumer whose
/// overlay names only its namespace pins it, vendors it, resolves it and passes
/// the gate. Every identifier scheme in the consumer's lock carries the
/// namespace (#2331), so the namespace is the one answer the consumer owes.
#[test]
fn a_hub_recipe_over_the_vendored_standard_publishes_and_a_small_consumer_passes_strict() {
    let hub = Hub::new("l1");
    let release = hub.release("1.0.0");
    let manifest = read(&release.out.join("package.yml"));
    assert!(
        manifest.contains(&format!("package: {HUB_PACKAGE}")),
        "{manifest}"
    );
    assert!(manifest.contains("form: flattened"), "{manifest}");
    assert!(
        !release.out.join("bundles").exists(),
        "a flattened package carries bundles"
    );

    let consumer = Consumer::small("l1", &release, "namespace: ACME\n");
    consumer.install(&release);
    consumer
        .strict()
        .ok("`check --strict` of the small consumer");

    let lock = consumer.lock();
    assert_eq!(
        text(at(&lock, &["lock", "package"])).as_deref(),
        Some(HUB_PACKAGE)
    );
    let schemes = keys(at(&lock, &["resolved", "identifier_schemes"]));
    assert!(
        !schemes.is_empty(),
        "the lock declares no identifier scheme"
    );
    for scheme in &schemes {
        assert_eq!(
            text(at(
                &lock,
                &["resolved", "identifier_schemes", scheme, "namespace"]
            ))
            .as_deref(),
            Some("ACME"),
            "the scheme `{scheme}` does not carry the consumer's namespace"
        );
    }
}

/// L2. The composer's fourth job, one exclusion for each vendored hub page,
/// becomes one glob. The census reports the three pages excluded under one
/// `exclusions` line, and the gate passes. The second arm drops the glob and the
/// same three pages are counted untyped, so the first arm cannot pass because
/// nothing was walked.
#[test]
fn one_glob_exclusion_covers_every_vendored_hub_page() {
    let hub = Hub::new("l2");
    let release = hub.release("1.0.0");
    let consumer = Consumer::small("l2", &release, "namespace: ACME\n");
    consumer.install(&release);

    let strict = consumer.strict().ok("`check --strict` with the exclusion");
    assert_eq!(strict.count("files"), HUB_PAGES.len(), "{}", strict.out);
    assert_eq!(strict.count("excluded"), HUB_PAGES.len(), "{}", strict.out);
    assert_eq!(strict.count("untyped"), 0, "{}", strict.out);
    assert_eq!(
        strict.exclusions(),
        vec![(HUB_PAGES.len(), "docs/org/**".to_owned())],
        "{}",
        strict.out
    );

    consumer.without_exclusion();
    consumer.resolve().ok("resolve without the exclusion");
    let bare = consumer.strict();
    assert_eq!(bare.count("files"), HUB_PAGES.len(), "{}", bare.out);
    assert_eq!(bare.count("excluded"), 0, "{}", bare.out);
    assert_eq!(
        bare.count("untyped"),
        HUB_PAGES.len(),
        "without the glob the hub's pages are not counted untyped\n{}",
        bare.out
    );
}

/// L3. The upgrade step. The hub publishes 1.0.0 and then 1.1.0. The consumer
/// writes the new pin, vendors and resolves, and that moves exactly two lines of
/// what a person edits, `version:` and `digest:`, and no line of the overlay.
/// The lock then names the new release and the gate passes.
#[test]
fn a_hub_release_moves_only_the_version_and_digest_lines_of_a_consumer() {
    let hub = Hub::new("l3");
    let first = hub.release("1.0.0");
    let consumer = Consumer::small("l3", &first, "namespace: ACME\n");
    consumer.install(&first);
    consumer.strict().ok("`check --strict` on 1.0.0");
    let before = consumer.hand_edited();

    let second = hub.release("1.1.0");
    assert_ne!(first.digest, second.digest, "two releases share one digest");
    consumer.upgrade(&second);
    let after = consumer.hand_edited();
    assert_only_the_pin_moved("the small consumer", &before, &after, &second);

    let lock = consumer.lock();
    assert_eq!(
        text(at(&lock, &["lock", "version"])).as_deref(),
        Some("1.1.0")
    );
    consumer.strict().ok("`check --strict` on 1.1.0");
}

/// L4. The bans. The flattened artifact carries no `bundles/`, so no `override`
/// in a bundle can reach a consumer, and the hub's copy of upstream's bundles is
/// byte for byte the shipped one, so the hub edited no bundle. No shelf path of
/// the artifact and no hand-edited consumer file holds a `docs/*/` wildcard
/// folder. Each consumer overlay this target writes is what an adopter writes.
#[test]
fn the_hub_ships_no_bundle_and_no_consumer_writes_a_wildcard_folder() {
    let hub = Hub::new("l4");
    let release = hub.release("1.0.0");
    assert!(
        !release.out.join("bundles").exists(),
        "the flattened artifact carries bundles"
    );
    assert_eq!(
        tree(&hub.upstream().join("bundles")),
        tree(&repository().join(".headwater/packages/headwater-standard/bundles")),
        "the hub edited a bundle of upstream"
    );

    let small = Consumer::small("l4-small", &release, SMALL_OVERLAY);
    let planner = Consumer::planner("l4-planner", &release, PLANNER_OVERLAY);
    let engineering = Consumer::engineering("l4-engineering", &release, ENGINEERING_OVERLAY);
    assert_no_wildcard_folder(&release, &[&small, &planner, &engineering]);
    for (name, overlay) in [
        ("the minimal overlay", "namespace: ACME\n"),
        ("the small overlay", SMALL_OVERLAY),
        ("the planner overlay", PLANNER_OVERLAY),
        ("the engineering overlay", ENGINEERING_OVERLAY),
    ] {
        assert_consumer_overlay(name, overlay, false);
    }
}

/// L5. The hub overlay is a sound taxonomy change today, written where an
/// adopter overlay goes. It resolves over the hub's plain release and passes
/// the gate with one document of each hub kind. So when I1 fails, it fails on
/// where the overlay is written, which is WS1's refusal, and not on what the
/// overlay says.
#[test]
fn the_hub_overlay_resolves_and_passes_strict_as_an_adopter_overlay_today() {
    let hub = Hub::new("l5");
    let release = hub.release("1.0.0");
    let overlay = format!(
        "namespace: ACME\n{}",
        hub_overlay(Decisions::Upstream, Layer::Adopter)
    );
    let consumer = Consumer::small("l5", &release, &overlay);
    consumer.install(&release);
    let planted = consumer.plant(Decisions::Upstream);
    assert_types_every_document("the hub overlay as an adopter overlay", &consumer, &planted);
}

// ---------------------------------------------------------------------------
// Workstream cases: each holds what its workstream of the epic added.
// ---------------------------------------------------------------------------

/// I1. The hub layer. The hub overlay adds, overrides and removes, the publish
/// exits 0, and the flattened taxonomy carries every added and overridden leaf
/// and none of the removed ones. The artifact equals a fresh resolution of the
/// recipe. A small consumer adds a `domain` value and one kind of its own,
/// resolves, and passes the gate with one document of each hub kind.
#[test]
fn a_hub_overlay_that_adds_overrides_and_removes_publishes_and_reaches_the_consumer() {
    let mut hub = Hub::new("i1");
    let overlay = hub_overlay(Decisions::Upstream, Layer::HubFromTheRepositoryRoot);
    assert!(
        !overlay.lines().any(|line| line.starts_with("namespace:")),
        "a published source declares no namespace (HW-DR-0025)"
    );
    hub.overlay(&overlay);
    let release = hub.release("1.0.0");

    let taxonomy = flattened(&release);
    for kind in ["proposal", "runbook"] {
        assert!(
            at(&taxonomy, &["kinds", kind]).is_some(),
            "the hub's kind `{kind}` is missing"
        );
    }
    assert_eq!(
        items(at(&taxonomy, &["facets", "domain", "values"])),
        vec!["shared"],
        "the hub's facet `domain` is missing"
    );
    let states = items(at(&taxonomy, &["facets", "status", "values"]));
    for state in ["proposed", "accepted"] {
        assert!(
            states.contains(&state.to_owned()),
            "the state `{state}` is missing: {states:?}"
        );
    }
    let transitions = ["regimes", "lifecycle", "standard", "transitions"];
    assert_eq!(
        items(at(&taxonomy, &[&transitions[..], &["draft"]].concat())),
        vec!["proposed", "current", "deprecated"],
        "the overridden lifecycle state is not the hub's"
    );
    assert!(at(&taxonomy, &[&transitions[..], &["proposed"]].concat()).is_some());
    assert_eq!(
        items(at(&taxonomy, &["kinds", "decision", "sections", "require"])),
        vec!["Context", "Options", "Decision", "Consequences"],
        "the overridden sections of `decision` are not the hub's"
    );
    assert!(
        at(&taxonomy, &["obligations", "OB-DR-3"]).is_none(),
        "the removed obligation reached the artifact"
    );
    assert!(
        !items(at(
            &taxonomy,
            &["regimes", "voice", "declarative", "forbid"]
        ))
        .contains(&"phased_rollout".to_owned()),
        "the item removed from a list reached the artifact"
    );
    assert!(
        hub.equivalent(&release),
        "the flattened artifact differs from a fresh resolution of the recipe"
    );

    let consumer = Consumer::small("i1", &release, SMALL_OVERLAY);
    assert_consumer_overlay("the small overlay", SMALL_OVERLAY, false);
    consumer.install(&release);
    let lock = consumer.lock();
    assert!(
        at(&lock, &["resolved", "kinds", "incident"]).is_some(),
        "the consumer's own kind is not in its lock"
    );
    assert_eq!(
        items(at(
            &lock,
            &["resolved", "kinds", "decision", "sections", "require"]
        )),
        vec!["Context", "Options", "Decision", "Consequences"],
        "the hub's override did not reach the consumer's lock"
    );
    assert_eq!(
        items(at(&lock, &["resolved", "facets", "domain", "values"])),
        vec!["shared", "billing"]
    );
    let planted = consumer.plant(Decisions::Upstream);
    assert_types_every_document("the small consumer", &consumer, &planted);
}

/// I2. The namespace in a shelf path. The hub writes its decision shelf once
/// with `{namespace_lower}`. Under `namespace: ACME` the lock carries the
/// literal `acme-*.md` and `headwater new` writes `acme-0001-<slug>.md`, and
/// under `namespace: BETA` it writes `beta-0001-<slug>.md`. Neither consumer
/// overrides the shelf.
#[test]
fn the_hub_decision_shelf_reads_the_namespace_of_each_consumer() {
    let mut hub = Hub::new("i2");
    hub.overlay(&hub_overlay(
        Decisions::Namespaced,
        Layer::HubFromTheRepositoryRoot,
    ));
    let release = hub.release("1.0.0");

    for (label, namespace) in [("i2-acme", "ACME"), ("i2-beta", "BETA")] {
        let overlay =
            SMALL_OVERLAY.replacen("namespace: ACME", &format!("namespace: {namespace}"), 1);
        assert_consumer_overlay(label, &overlay, false);
        let consumer = Consumer::small(label, &release, &overlay);
        consumer.install(&release);
        let lower = namespace.to_lowercase();
        let lock = consumer.lock();
        assert_eq!(
            text(at(&lock, &["resolved", "shelves", "decisions", "path"])),
            Some(format!("docs/design/{{domain}}/{lower}-*.md")),
            "the lock does not carry the namespace literally"
        );
        let new = consumer.run(&[
            "new",
            "decision",
            "--title",
            "Pick a queue",
            "--summary",
            "We pick one queue.",
            "--facet",
            "domain=billing",
            "--now",
            "2026-12-08",
        ]);
        assert_eq!(
            new.code,
            Some(0),
            "{label}: `new decision` refused: {new:#?}"
        );
        let written = consumer
            .at()
            .join(format!("docs/design/billing/{lower}-0001-pick-a-queue.md"));
        assert!(
            written.is_file(),
            "{label}: `new` did not write {}: {new:#?}",
            written.display()
        );
        consumer
            .strict()
            .ok(&format!("`check --strict` of {label}"));
    }
}

/// I3. The planner monorepo. `.headwater/` is at the repository root, the
/// corpus is `docs/planner`, and the hub's shelves are used as written with no
/// consumer edit. Every document under the root is typed, the other team's
/// pages beside it are outside the count, and a decision under the root governs
/// code under `servers/`, which `explain` names.
#[test]
fn the_planner_monorepo_types_every_document_under_its_root_and_binds_code_outside_it() {
    let mut hub = Hub::new("i3");
    hub.overlay(&hub_overlay(Decisions::Upstream, Layer::Hub));
    let release = hub.release("1.0.0");
    let planner = Consumer::planner("i3", &release, PLANNER_OVERLAY);
    planner.install(&release);
    let planted = planner.plant(Decisions::Upstream);
    assert_types_every_document("the planner", &planner, &planted);

    let explain = planner.run(&["explain", "servers/x/A.java"]);
    assert_eq!(explain.code, Some(0), "{explain:#?}");
    assert!(
        explain.out.contains(&planted[2]),
        "`explain` does not name the decision that governs the code: {explain:#?}"
    );
}

/// I4. The engineering monorepo, whose corpus is under `doc/engineering`. A
/// `docs/*/...` wildcard cannot reach it, so only shelf paths read from the
/// corpus root type it.
#[test]
fn the_engineering_monorepo_types_every_document_under_doc_engineering() {
    let mut hub = Hub::new("i4");
    hub.overlay(&hub_overlay(Decisions::Upstream, Layer::Hub));
    let release = hub.release("1.0.0");
    let engineering = Consumer::engineering("i4", &release, ENGINEERING_OVERLAY);
    engineering.install(&release);
    let planted = engineering.plant(Decisions::Upstream);
    assert_types_every_document("the engineering monorepo", &engineering, &planted);
}

/// D, the decisive case. One hub and three consumers, with no composer. Each
/// consumer passes the gate, types every document under its root and writes
/// only what an adopter writes. A second hub release moves the pin of each
/// consumer, its `version:` and `digest:` lines, and nothing else, and each
/// still passes. L4's bans hold over all of it.
#[test]
fn a_hub_and_three_consumers_pass_strict_with_no_composer_and_a_release_moves_only_the_pin() {
    let mut hub = Hub::new("d");
    hub.overlay(&hub_overlay(Decisions::Namespaced, Layer::Hub));
    let first = hub.release("1.0.0");

    let consumers = [
        (
            "the small repository",
            Consumer::small("d-small", &first, SMALL_OVERLAY),
            SMALL_OVERLAY,
        ),
        (
            "the planner monorepo",
            Consumer::planner("d-planner", &first, PLANNER_OVERLAY),
            PLANNER_OVERLAY,
        ),
        (
            "the engineering monorepo",
            Consumer::engineering("d-engineering", &first, ENGINEERING_OVERLAY),
            ENGINEERING_OVERLAY,
        ),
    ];
    let mut planted = Vec::new();
    for (name, consumer, overlay) in &consumers {
        assert_consumer_overlay(name, overlay, false);
        consumer.install(&first);
        let documents = consumer.plant(Decisions::Namespaced);
        assert_types_every_document(name, consumer, &documents);
        planted.push(documents);
    }

    let before: Vec<_> = consumers
        .iter()
        .map(|(_, consumer, _)| consumer.hand_edited())
        .collect();
    let second = hub.release("1.1.0");
    assert_ne!(first.digest, second.digest, "two releases share one digest");
    for (((name, consumer, _), before), documents) in consumers.iter().zip(&before).zip(&planted) {
        consumer.upgrade(&second);
        assert_only_the_pin_moved(name, before, &consumer.hand_edited(), &second);
        assert_types_every_document(name, consumer, documents);
    }

    assert!(
        !second.out.join("bundles").exists(),
        "the artifact carries bundles"
    );
    let refs: Vec<&Consumer> = consumers.iter().map(|(_, consumer, _)| consumer).collect();
    assert_no_wildcard_folder(&second, &refs);

    the_guide_runs_as_written();
}

// ---------------------------------------------------------------------------
// The guide. The decisive case runs the blocks of the how-to as they are
// written, so that the guide and this target cannot drift apart.
// ---------------------------------------------------------------------------

/// The how-to an adopter follows to share one taxonomy with no composer.
const GUIDE: &str =
    "docs/how-to/share-one-organization-taxonomy-across-repositories-without-a-composer.md";

/// The placeholder the guide writes where a consumer's digest goes.
const GUIDE_DIGEST: &str = "sha256:<the digest from release.yml>";

/// The text of the guide.
fn guide() -> String {
    read(&repository().join(GUIDE))
}

/// The bodies of the guide's fenced blocks that open with `fence`.
fn guide_fenced(fence: &str) -> Vec<String> {
    let guide = guide();
    let opening = format!("```{fence}\n");
    let mut found = Vec::new();
    let mut rest = guide.as_str();
    while let Some(open) = rest.find(&opening) {
        let body = &rest[open + opening.len()..];
        let close = body.find("```").expect("a fenced block closes");
        found.push(body[..close].to_owned());
        rest = &body[close + 3..];
    }
    found
}

/// The one fenced YAML block of the guide whose first line is `# <file>`,
/// without that line.
fn guide_block(file: &str) -> String {
    let marker = format!("# {file}\n");
    let found: Vec<String> = guide_fenced("yaml")
        .iter()
        .filter_map(|body| body.strip_prefix(&marker).map(str::to_owned))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the guide holds {} blocks for {file}",
        found.len()
    );
    found.into_iter().next().expect("one block")
}

/// The one `headwater` command of the guide's shell blocks that opens with
/// `prefix`, split into its arguments after the program name. The guide quotes
/// no argument, so a split on white space is the command as a shell reads it.
fn guide_command(prefix: &[&str]) -> Vec<String> {
    let found: Vec<Vec<String>> = guide_fenced("sh")
        .iter()
        .flat_map(|body| {
            body.lines()
                .filter_map(|line| line.strip_prefix("headwater "))
                .map(|arguments| arguments.split_whitespace().map(str::to_owned).collect())
                .collect::<Vec<Vec<String>>>()
        })
        .filter(|command: &Vec<String>| {
            command.len() >= prefix.len()
                && command.iter().zip(prefix).all(|(have, want)| have == want)
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the guide runs `headwater {}` {} times",
        prefix.join(" "),
        found.len()
    );
    found.into_iter().next().expect("one command")
}

/// Run `arguments` with `directory` as the working directory and no `--root`,
/// as a person runs a command of the guide.
fn run_in(directory: &Path, arguments: &[String]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Follow the guide from the hub's publish to a consumer's second release: its
/// recipe, its hub layer, its publish command, its consumer declaration and
/// overlay, its consumer commands and its `new` example, each as written.
fn the_guide_runs_as_written() {
    let mut hub = Hub::new("guide");
    let layer = guide_block("upstream/headwater-standard/assemblies/acme/overlay.yml");
    assert!(
        !layer.lines().any(|line| line.starts_with("namespace:")),
        "the guide's hub layer declares a namespace (HW-DR-0025)"
    );
    hub.overlay(&layer);

    // The recipe: the guide's block is the recipe `Hub::recipe` writes, but for
    // the upstream version, which the guide tells the reader to fill in.
    let from = hub.recipe("1.0.0");
    let written = read(&from.join("assemblies/acme/assembly.yml"));
    let recipe: String = guide_block("upstream/headwater-standard/assemblies/acme/assembly.yml")
        .lines()
        .map(|line| {
            if line.starts_with("  package: headwater/standard@") {
                format!("  package: {}\n", hub.upstream_pin())
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    assert_eq!(
        recipe, written,
        "the guide's recipe is not the recipe the hub writes"
    );

    // The publish, run in the hub as the guide writes it.
    let publish = guide_command(&["taxonomy", "publish"]);
    run_in(hub.at(), &publish).ok("the guide's publish");
    let folder = publish
        .iter()
        .skip_while(|argument| *argument != "--out")
        .nth(1)
        .expect("the guide's publish names --out");
    assert!(
        guide().contains(&format!("`{folder}/release.yml`")),
        "the guide reads the digest from another folder than its publish writes, `{folder}`"
    );
    let out = hub.at().join(folder);
    assert!(
        !out.join("bundles").exists(),
        "the guide's release carries bundles"
    );
    let record = release::read(&read(&out.join("release.yml"))).expect("the release record reads");
    let first = Release {
        out,
        version: record.version,
        digest: record.digest,
    };

    // The consumer: the guide's declaration, with the pin filled in, is the
    // declaration of the planner monorepo, and the guide's overlay is its
    // overlay.
    let overlay = guide_block(".headwater/overlay.yml");
    assert_consumer_overlay("the guide's consumer overlay", &overlay, true);
    let declared = guide_block(".headwater/taxonomy.yml")
        .lines()
        .find_map(|line| line.strip_prefix("  namespace: "))
        .expect("the guide's declaration states the namespace")
        .to_owned();
    let planner = Consumer::planner_declaring("guide", &first, &overlay, Some(&declared));
    let declaration = guide_block(".headwater/taxonomy.yml")
        .replace(
            "  version: 1.0.0\n",
            &format!("  version: {}\n", first.version),
        )
        .replace(GUIDE_DIGEST, &first.digest);
    assert_eq!(
        declaration,
        read(&planner.declaration()),
        "the guide's consumer declaration is not the planner's"
    );

    // The consumer's commands, in the guide's order, with the release folder
    // the guide tells the reader to write in place of its example path.
    for prefix in [
        &["taxonomy", "vendor"][..],
        &["taxonomy", "resolve"],
        &["check", "--strict"],
    ] {
        let mut command = guide_command(prefix);
        if prefix[1] == "vendor" {
            *command.last_mut().expect("vendor names a folder") = first
                .out
                .to_str()
                .expect("the release path is UTF-8")
                .to_owned();
        }
        run_in(planner.at(), &command).ok(&format!("the guide's `headwater {}`", prefix.join(" ")));
    }
    assert_eq!(
        text(at(
            &planner.lock(),
            &["resolved", "shelves", "runbooks", "path"]
        )),
        Some("docs/planner/runbooks/**".to_owned()),
        "the guide's runbook shelf is not under the planner's root"
    );

    // The guide's `new` example writes where the guide says.
    let new = planner.run(&[
        "new",
        "decision",
        "--title",
        "Pick a queue",
        "--facet",
        "domain=planner",
    ]);
    assert_eq!(
        new.code,
        Some(0),
        "the guide's `new decision` refused: {new:#?}"
    );
    assert!(
        planner
            .at()
            .join("docs/planner/decisions/plan-0001-pick-a-queue.md")
            .is_file(),
        "the guide's `new decision` wrote elsewhere: {new:#?}"
    );

    // A second hub release moves the pin and nothing else.
    let before = planner.hand_edited();
    let second = hub.release("1.1.0");
    planner.upgrade(&second);
    assert_only_the_pin_moved(
        "the guide's consumer",
        &before,
        &planner.hand_edited(),
        &second,
    );
}
