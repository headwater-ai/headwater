// SPDX-License-Identifier: Apache-2.0
//! `headwater init --harness --plugin <dir>`: the harness set as one folder
//! that Claude Code and the Copilot CLI load as a plugin (#2576).
//!
//! `docs/interfaces/headwater-init.md` is the contract, under "The agent
//! plugin".
//!
//! **A plugin loads in every repository of a person**, and each rule here
//! follows from that. The entries are silent where the project has no
//! declaration, the MCP server then answers with no tool, and no hook runs a
//! file of the project. [`Place::Plugin`] is where the entries differ from the
//! ones a repository commits, and one source makes both.
//!
//! **Each tool has its own manifest and its own copy of the agent** (#3007).
//! Claude Code applies `effort` from the agent of a plugin, and the Copilot CLI
//! warns about it. Claude Code reads [`MANIFEST`] alone, and the `agents` of
//! that file names [`CLAUDE_AGENT`]. The Copilot CLI reads [`COPILOT_MANIFEST`]
//! first, which names no agent, so it reads the folder `agents/`.
//!
//! **One manifest records the folder.** In [`MANIFEST`], `metadata.headwater`
//! holds a digest of each other file, and one digest of that manifest with the
//! value blank. So this engine can tell a folder that another engine wrote from one
//! that somebody edited, and it can name the file. A digest is no signature:
//! [`plain`] refuses a recorded path that leaves the folder.

use crate::harness::{installed, version_command, File, Form, Place, HOOK_ENTRIES, SESSION, SET};
use crate::harness_selection::Tool;
use crate::split::Printed;
use headwater_check::paint::visible;
use headwater_yaml::json::Json;
use std::path::Path;

/// The variable that an entry and the server of the plugin set. An engine that
/// is older than the plugin ignores a variable and refuses an unknown flag.
pub const VARIABLE: &str = "HEADWATER_PLUGIN";

/// The path of the manifest of Claude Code. It records the folder, so the step
/// writes it last.
pub const MANIFEST: &str = ".claude-plugin/plugin.json";

/// The path of the manifest of the Copilot CLI, which looks here before it
/// looks at [`MANIFEST`].
const COPILOT_MANIFEST: &str = ".plugin/plugin.json";

/// The path of the agent for Claude Code. It is not in `agents/`, because the
/// Copilot CLI reads each agent there.
const CLAUDE_AGENT: &str = "claude-code/headwater-maintainer.md";

const NAME: &str = "headwater";
const HOOKS: &str = "hooks/hooks.json";
const SERVER: &str = ".mcp.json";

/// The most names of other files that one run prints.
const OTHERS_AT_MOST: usize = 20;

/// Every file of the plugin that the engine of `version` writes, with the
/// manifest last.
pub fn files(version: &str) -> Vec<File> {
    let mut files: Vec<File> = SET
        .iter()
        .flat_map(|member| {
            let of = |path: String, tool| File {
                path,
                bytes: installed(&member.rendered(tool, None)),
            };
            match member.form {
                Form::Skill => vec![of(format!("skills/{}/SKILL.md", member.name), None)],
                Form::Agent => vec![
                    of(format!("agents/{}.md", member.name), Some(Tool::CopilotCli)),
                    of(CLAUDE_AGENT.to_string(), Some(Tool::ClaudeCode)),
                ],
            }
        })
        .collect();
    files.push(File {
        path: HOOKS.to_string(),
        bytes: hooks(version),
    });
    files.push(File {
        path: crate::harness_engines::PROGRAM_FILE.to_string(),
        bytes: crate::harness_engines::PROGRAM.to_string(),
    });
    files.push(File {
        path: SERVER.to_string(),
        bytes: server(version),
    });
    files.push(File {
        path: COPILOT_MANIFEST.to_string(),
        bytes: Json::object(identity(version)).render_pretty(),
    });
    recorded(version, files)
}

/// `files` and the manifest that records them.
pub fn recorded(version: &str, mut files: Vec<File>) -> Vec<File> {
    let blank = manifest(version, &files, "");
    let digest = headwater_hash::digest(blank.as_bytes());
    files.push(File {
        path: MANIFEST.to_string(),
        bytes: manifest(version, &files, &digest),
    });
    files
}

/// The members that the two manifests share.
fn identity(version: &str) -> Vec<(&'static str, Json)> {
    vec![
        ("name", Json::string(NAME)),
        ("version", Json::string(version)),
        (
            "description",
            Json::string(
                "Skills, hooks, a maintainer agent and an MCP server for a repository whose \
                 documents Headwater checks. It is silent in each other repository.",
            ),
        ),
        (
            "author",
            Json::object([("name", Json::string("Headwater"))]),
        ),
        ("repository", Json::string(env!("CARGO_PKG_REPOSITORY"))),
        ("license", Json::string(env!("CARGO_PKG_LICENSE"))),
    ]
}

/// [`MANIFEST`]. Claude Code takes a path of `agents` with `./` alone, and that
/// member replaces its search of the folder `agents/`.
fn manifest(version: &str, files: &[File], digest: &str) -> String {
    let each = files
        .iter()
        .map(|file| {
            let digest = headwater_hash::digest(file.bytes.as_bytes());
            (file.path.clone(), Json::string(digest))
        })
        .collect();
    let record = Json::object([
        ("digest", Json::string(digest)),
        ("files", Json::Object(each)),
    ]);
    let agents = vec![Json::string(format!("./{CLAUDE_AGENT}"))];
    let mut members = identity(version);
    members.push(("agents", Json::Array(agents)));
    members.push(("metadata", Json::object([("headwater", record)])));
    Json::object(members).render_pretty()
}

/// `hooks/hooks.json`: the entry that compares versions, and then the entries
/// that a repository commits, in the same groups.
fn hooks(version: &str) -> String {
    let hook = |command: String, timeout: u32| {
        Json::object([
            ("type", Json::string("command")),
            ("command", Json::string(command)),
            ("timeout", Json::Raw(timeout.to_string())),
        ])
    };
    type Groups = Vec<(Option<&'static str>, Vec<Json>)>;
    let mut events: Vec<(&'static str, Groups)> = vec![(
        "SessionStart",
        vec![(None, vec![hook(version_command(version), 15)])],
    )];
    // The entry above is the one on `SessionStart`, for a plugin.
    for entry in HOOK_ENTRIES.iter().filter(|entry| entry.hook != SESSION) {
        let one = hook(entry.command_in(Place::Plugin(version)), entry.timeout);
        let at = events.iter().position(|(event, _)| *event == entry.event);
        let at = at.unwrap_or_else(|| {
            events.push((entry.event, Vec::new()));
            events.len() - 1
        });
        let groups = &mut events[at].1;
        match groups.iter_mut().find(|(of, _)| *of == entry.matcher) {
            Some((_, hooks)) => hooks.push(one),
            None => groups.push((entry.matcher, vec![one])),
        }
    }
    let group = |(matcher, hooks): (Option<&'static str>, Vec<Json>)| {
        let matcher = matcher.map(|text| ("matcher", Json::string(text)));
        Json::object(matcher.into_iter().chain([("hooks", Json::Array(hooks))]))
    };
    let events = events.into_iter().map(|(event, groups)| {
        let groups = groups.into_iter().map(group).collect();
        (event, Json::Array(groups))
    });
    Json::object([("hooks", Json::object(events))]).render_pretty()
}

/// `.mcp.json`. `sh` starts the server, because a name on the `PATH` cannot
/// take the build that the repository pins (#2986). The Copilot CLI starts the
/// server of a plugin in the folder of the plugin, and `cwd` moves it to the
/// project. Claude Code starts it there with `cwd` or without it.
fn server(version: &str) -> String {
    let arguments = ["-c".to_string(), crate::harness_engines::server_line()];
    let server = Json::object([
        ("command", Json::string("sh")),
        ("args", Json::Array(arguments.map(Json::string).to_vec())),
        ("cwd", Json::string(".")),
        ("env", Json::object([(VARIABLE, Json::string(version))])),
    ]);
    let servers = Json::object([(NAME, server)]);
    Json::object([("mcpServers", servers)]).render_pretty()
}

/// What the manifest on disk says about the folder.
enum Record {
    Absent,
    /// Nobody edited it since the engine of `version` wrote it.
    Intact {
        version: String,
        files: Vec<(String, String)>,
    },
    Edited,
    /// It names another plugin, or none.
    Another(String),
}

fn record_of(existing: Option<&[u8]>) -> Record {
    let Some(existing) = existing else {
        return Record::Absent;
    };
    let read_as_lf = headwater_hash::lf(existing);
    let Ok(text) = std::str::from_utf8(&read_as_lf) else {
        return Record::Edited;
    };
    let field = |steps: &[&str]| {
        let steps: Vec<String> = steps.iter().map(ToString::to_string).collect();
        headwater_yaml::json::field(text, &steps)
    };
    let name = field(&["name"]).unwrap_or_default();
    if name != NAME {
        return Record::Another(name);
    }
    let intact = || {
        let digest = field(&["metadata", "headwater", "digest"])?;
        let line = |value: &str| format!("\"digest\": \"{value}\"");
        let blank = text.replacen(&line(&digest), &line(""), 1);
        if headwater_hash::digest(blank.as_bytes()) != digest {
            return None;
        }
        let version = field(&["version"])?;
        let loaded = headwater_yaml::load(text).ok()?;
        let mut value = loaded.value;
        for step in ["metadata", "headwater", "files"] {
            value = value.as_map()?.get(step)?.value.clone();
        }
        let files = value.as_map()?.iter().map(|entry| {
            let path = entry.key.value.clone();
            let digest = entry.value.value.as_scalar()?.text.clone();
            plain(&path).then_some((path, digest))
        });
        let files = files.collect::<Option<Vec<_>>>()?;
        Some(Record::Intact { version, files })
    };
    intact().unwrap_or(Record::Edited)
}

/// Whether a recorded path is one that this step can have written: parts
/// between `/`, and none that leaves the folder on any host.
fn plain(path: &str) -> bool {
    !path.contains(['\\', ':']) && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// What a path of the folder holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Absent,
    /// The bytes of this engine.
    Current,
    /// The bytes of another engine, which nobody edited.
    Earlier,
    Edited,
}

/// The folder, read and decided. Nothing is written yet.
struct Folder {
    record: Record,
    /// Each file of this engine, in the order of [`files`].
    set: Vec<(File, State)>,
    /// Each file that the manifest records and this set does not have, and
    /// whether nobody edited it. The step deletes these files and no other: a
    /// file that carries the record of `init --harness` can belong to a
    /// repository, or to another plugin, below the folder.
    left: Vec<(String, bool)>,
    /// Each other file.
    others: Vec<String>,
}

impl Folder {
    fn read(dir: &Path) -> Result<Folder, String> {
        match std::fs::metadata(dir) {
            Ok(found) if !found.is_dir() => return Err("it is not a directory".to_string()),
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(error.to_string());
            }
            _ => {}
        }
        let read = |path: &str| crate::harness::read(dir, path);
        let record = record_of(read(MANIFEST)?.as_deref());
        let listed: &[(String, String)] = match &record {
            Record::Intact { files, .. } => files,
            _ => &[],
        };
        let as_recorded = |path: &str, bytes: &[u8]| {
            let digest = headwater_hash::digest(&headwater_hash::lf(bytes));
            listed.iter().any(|(of, is)| of == path && *is == digest)
        };
        let mut set = Vec::new();
        for file in files(headwater_resolve::release::ENGINE) {
            let state = match read(&file.path)? {
                None => State::Absent,
                Some(bytes) if *headwater_hash::lf(&bytes) == *file.bytes.as_bytes() => {
                    State::Current
                }
                Some(_) if file.path == MANIFEST => match record {
                    Record::Intact { .. } => State::Earlier,
                    _ => State::Edited,
                },
                Some(bytes) if as_recorded(&file.path, &bytes) => State::Earlier,
                Some(bytes) if crate::harness::installed_as(&bytes) == Some(true) => State::Earlier,
                Some(_) => State::Edited,
            };
            set.push((file, state));
        }
        let ours = |path: &str| set.iter().any(|(file, _)| file.path == path);
        let mut left = Vec::new();
        for (path, _) in listed.iter().filter(|(path, _)| !ours(path)) {
            if let Some(bytes) = read(path)? {
                left.push((path.clone(), as_recorded(path, &bytes)));
            }
        }
        let mut others = Vec::new();
        let mut found = Vec::new();
        walk(dir, "", &mut found)?;
        for (path, link) in found {
            let under = format!("{path}/");
            if ours(&path)
                || left.iter().any(|(of, _)| *of == path)
                || (link && set.iter().any(|(file, _)| file.path.starts_with(&under)))
            {
                continue;
            }
            others.push(path);
        }
        Ok(Folder {
            record,
            set,
            left,
            others,
        })
    }

    /// The lines that name each other file.
    fn others(&self, shown: &str, verb: &str) -> String {
        let named = self.others.iter().take(OTHERS_AT_MOST).map(|path| {
            let path = visible(path);
            format!("{verb} {shown}/{path}, which is not a file of the plugin\n")
        });
        let more = self.others.len().saturating_sub(OTHERS_AT_MOST);
        let more = (more > 0).then(|| format!("and {more} more files\n"));
        named.chain(more).collect()
    }
}

/// Every file under `dir`, with `/` between the parts of its path, and whether
/// it is a symbolic link. It follows no link and skips `.git`, because the
/// folder can be the root of a repository.
fn walk(dir: &Path, below: &str, into: &mut Vec<(String, bool)>) -> Result<(), String> {
    let at = dir.join(below);
    let why = |error: std::io::Error| format!("cannot read {}: {error}", at.display());
    let entries = match std::fs::read_dir(&at) {
        Err(error) if below.is_empty() && error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(());
        }
        entries => entries.map_err(why)?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(why)?;
        let kind = entry.file_type().map_err(why)?;
        names.push((entry.file_name().to_string_lossy().into_owned(), kind));
    }
    names.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, kind) in names {
        let path = match below {
            "" => name,
            below => format!("{below}/{name}"),
        };
        if path == ".git" {
            continue;
        }
        match kind.is_dir() {
            true => walk(dir, &path, into)?,
            false => into.push((path, kind.is_symlink())),
        }
    }
    Ok(())
}

/// The first part of `path` under `dir` that is a symbolic link.
fn link_on(dir: &Path, path: &str) -> Option<String> {
    let mut at = String::new();
    path.split('/').find_map(|part| {
        if !at.is_empty() {
            at.push('/');
        }
        at.push_str(part);
        std::fs::symlink_metadata(dir.join(&at))
            .is_ok_and(|found| found.file_type().is_symlink())
            .then(|| at.clone())
    })
}

/// Write the plugin into `dir`, or compare the folder with this engine.
pub fn run(dir: &str, check: bool) -> Printed {
    let shown = visible(dir.trim_end_matches('/')).into_owned();
    if shown.is_empty() {
        return failed(&["`--plugin` takes the path of a folder".to_string()]);
    }
    let dir = Path::new(dir);
    let folder = match Folder::read(dir) {
        Ok(folder) => folder,
        Err(why) => return failed(&[format!("the plugin folder {shown}: {why}")]),
    };
    match check {
        true => compare(&folder, &shown),
        false => write(dir, &folder, &shown),
    }
}

fn failed(lines: &[String]) -> Printed {
    Printed {
        out: String::new(),
        err: lines
            .iter()
            .map(|line| format!("headwater: {line}\n"))
            .collect(),
        ok: false,
    }
}

const EDITED: &str = "holds a file that somebody edited, or that Headwater did not write";

/// The line about a manifest of another plugin.
fn another(shown: &str, name: &str) -> String {
    let name = visible(name);
    format!("{shown}/{MANIFEST} is the manifest of another plugin: its `name` is `{name}`")
}

fn compare(folder: &Folder, shown: &str) -> Printed {
    let engine = headwater_resolve::release::ENGINE;
    let manifest = folder.set.last().map(|(_, state)| *state);
    // One line stands for every file that the other engine wrote.
    let other = match &folder.record {
        Record::Intact { version, files } if manifest != Some(State::Current) => {
            Some((version, files))
        }
        _ => None,
    };
    let mut lines = Vec::new();
    if let Some((version, _)) = other {
        let version = visible(version);
        lines.push(match version == engine {
            true => format!("{shown} is the plugin that another build of engine {engine} wrote"),
            false => {
                format!("{shown} is the plugin of engine {version}, and this engine is {engine}")
            }
        });
    }
    for (file, state) in &folder.set {
        let path = &file.path;
        match (state, &folder.record) {
            (State::Edited, Record::Another(name)) if path == MANIFEST => {
                lines.push(another(shown, name));
            }
            (State::Edited, _) => lines.push(format!("{shown}/{path} {EDITED}")),
            (State::Absent, _)
                if other.is_none_or(|(_, files)| files.iter().any(|(of, _)| of == path)) =>
            {
                lines.push(format!("{shown}/{path} is absent"));
            }
            (State::Earlier, _) if other.is_none() => {
                lines.push(format!("{shown}/{path} holds the copy of another engine"));
            }
            _ => {}
        }
    }
    for (path, _) in folder.left.iter().filter(|(_, intact)| !intact) {
        lines.push(format!("{shown}/{} {EDITED}", visible(path)));
    }
    let others = folder.others(shown, "found");
    if lines.is_empty() {
        let count = folder.set.len();
        return Printed {
            out: format!(
                "{others}the {count} files of the plugin in {shown} are those of engine {engine}\n"
            ),
            err: String::new(),
            ok: true,
        };
    }
    lines.push(format!(
        "`headwater init --harness --plugin {shown}` writes the set, and it refuses a file that \
         somebody edited"
    ));
    Printed {
        out: others,
        ..failed(&lines)
    }
}

fn write(dir: &Path, folder: &Folder, shown: &str) -> Printed {
    let mut refused = Vec::new();
    for (file, state) in &folder.set {
        let path = &file.path;
        match (state, &folder.record) {
            (State::Current, _) => {}
            (State::Edited, Record::Another(name)) if path == MANIFEST => {
                refused.push(another(shown, name));
            }
            (State::Edited, _) => refused.push(format!("{shown}/{path} {EDITED}")),
            _ => refused
                .extend(link_on(dir, path).map(|link| {
                    format!("{shown}/{link} is a symbolic link, on the way to {path}")
                })),
        }
    }
    for (path, intact) in &folder.left {
        let link = link_on(dir, path);
        let path = visible(path);
        match link {
            _ if !intact => refused.push(format!("{shown}/{path} {EDITED}")),
            Some(link) => {
                let link = visible(&link);
                refused.push(format!(
                    "{shown}/{link} is a symbolic link, on the way to {path}"
                ));
            }
            None => {}
        }
    }
    if !refused.is_empty() {
        refused.push(
            "nothing was written and nothing was deleted. Move each file above away or delete it, \
             and run the step again"
                .to_string(),
        );
        return failed(&refused);
    }
    let mut out = String::new();
    let stopped = |out: String, why: String| Printed {
        out,
        ..failed(&[why])
    };
    let owed: Vec<&File> = folder
        .set
        .iter()
        .filter(|(_, state)| *state != State::Current)
        .map(|(file, _)| file)
        .collect();
    let settled = owed.is_empty() && folder.left.is_empty();
    let put = |file: &File| -> Result<String, String> {
        let at = dir.join(&file.path);
        let why = |error| format!("cannot write {shown}/{}: {error}", file.path);
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent).map_err(why)?;
        }
        std::fs::write(&at, &file.bytes).map_err(why)?;
        Ok(format!("wrote {shown}/{}\n", file.path))
    };
    // The manifest goes last. A run that stops early leaves the record of the
    // earlier set, and the next run then finds nothing that it did not write.
    let (manifest, first): (Vec<&File>, Vec<&File>) =
        owed.into_iter().partition(|file| file.path == MANIFEST);
    for file in first {
        match put(file) {
            Ok(line) => out += &line,
            Err(why) => return stopped(out, why),
        }
    }
    for (path, _) in &folder.left {
        if let Err(why) = crate::harness_selection::remove(dir, path) {
            return stopped(out, why);
        }
        let path = visible(path);
        out += &format!("deleted {shown}/{path}, a file of the plugin of another engine\n");
    }
    for file in manifest {
        match put(file) {
            Ok(line) => out += &line,
            Err(why) => return stopped(out, why),
        }
    }
    out += &folder.others(shown, "kept");
    let count = folder.set.len();
    let engine = headwater_resolve::release::ENGINE;
    out += &match settled {
        true => format!(
            "the {count} files of the plugin in {shown} are already those of engine {engine}, so \
             nothing was written\n"
        ),
        false => format!("{shown} is the plugin of engine {engine}\n"),
    };
    Printed {
        out,
        err: String::new(),
        ok: true,
    }
}
