// SPDX-License-Identifier: Apache-2.0
//! The one crate of this engine that opens a socket.
//!
//! [HW-DR-0075](../../../../docs/decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)
//! lets `headwater taxonomy vendor` take a location as well as a directory, on
//! the condition that the client lives in a crate no part of the checking loop
//! links. This is that crate, and `headwater-cli` is its only dependent.
//! `crates/cli/tests/network_boundary.rs` reads `engine/Cargo.lock` and fails
//! when any other crate reaches this one or the packages under it.
//!
//! A location is the URL of a published artifact zip, the shape
//! `release-taxonomy.yml` writes: `headwater-standard-<version>.zip`, with the
//! artifact at the root of the archive. This crate downloads it, follows
//! redirects (a release asset answers with a 302 to another host), unpacks it
//! into a new temporary directory and hands back that directory. It checks
//! nothing about the bytes. The digest check stays in
//! `headwater_resolve::package::vendor`, which reads the directory exactly as
//! it reads one a person fetched by hand.
//!
//! [HW-DR-0187](../../../../docs/decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md)
//! lets one more verb reach this crate. `headwater releases` reads the release
//! index through [`fetch_bytes`], which is the same request with no
//! credential, and which unpacks nothing and writes no file.
//!
//! An https request goes through the proxy that the first of `ALL_PROXY`,
//! `HTTPS_PROXY` and `HTTP_PROXY` names, in either case, unless `NO_PROXY`
//! excludes the host. A plain-http request goes to a loopback host alone and
//! never through a proxy.
//!
//! A fetch is bounded in time. Each connection must open within
//! [`CONNECT_TIMEOUT`] (10 s), and the whole fetch, every redirect and the
//! body included, must finish within [`TOTAL_TIMEOUT`] (30 s). A server that
//! accepts the connection and never answers is refused with a sentence that
//! names the location and the bound, and the verb exits 1.
//!
//! The caller can hand over a [`Credential`]. The first request carries it,
//! where that request goes to the origin the credential is bound to, and no
//! redirected request does. No message of this crate holds it, and each one
//! prints an address as [`shown`] gives it.
//!
//! The temporary directory holds a `.lock` file that the fetch locks for as
//! long as the directory lives. A process that a signal stops never removes
//! its directory, but the operating system releases its lock. So each fetch
//! first removes every `headwater-fetch-*` directory under the system
//! temporary directory whose lock it can take. It also removes one that holds
//! an artifact and no `.lock`, because no live fetch has a directory in that
//! state. It leaves the rest.

mod credential;

pub use credential::{shown, Credential, AUTHORIZATION, ORIGIN};

use credential::Origin;
use std::fmt;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The largest body this reads. A published taxonomy artifact is well under a
/// megabyte; the cap is there so that a wrong URL cannot fill the disk.
const LIMIT: u64 = 64 * 1024 * 1024;

/// The largest body [`fetch_bytes`] reads. A release index is text with a few
/// lines for each release. The cap is lower than [`LIMIT`] because the caller
/// holds the whole body in memory and parses it.
const TEXT_LIMIT: u64 = 4 * 1024 * 1024;

/// The most bytes one fetch writes to disk when it unpacks, counted on the
/// bytes written and not on the sizes the archive declares, which can lie. It
/// is the same number as `LIMIT` for the same reason: the most the fetch
/// writes should be the most it is willing to read. The published
/// `headwater-standard` artifact unpacks to 392,598 bytes, so an honest
/// artifact never meets it.
const UNPACKED_LIMIT: u64 = 64 * 1024 * 1024;

/// The most members, directory entries included, that one fetch unpacks. A
/// member costs a file or a directory however few bytes it holds, so the byte
/// bound alone lets an archive of 60,000 empty members (5.7 MB) create 60,000
/// files, which the hostile-input review of #1806 (finding L1, 2026-11-20)
/// measured unpacking in 0.28 s. The vendored
/// `headwater-standard` package holds 43 files, so an honest artifact is two
/// orders of magnitude under this count.
const UNPACKED_MEMBERS: usize = 4096;

/// The most redirects one fetch follows. A release asset takes one.
const MAX_REDIRECTS: u32 = 10;

/// The longest one connection may take to open, the TLS handshake and any
/// proxy included. A host that does not answer the connection fails here.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest one whole fetch may take, from the first request through every
/// redirect to the last byte of the body. The bound is on the fetch and not
/// on one request, so that eleven slow hops cannot take eleven times as long.
/// The published artifact is under a megabyte, so an honest server meets it
/// with a wide margin.
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30);

/// The prefix of every temporary directory a fetch makes, which the sweep
/// reads to find the directories a dead fetch left.
const SCRATCH_PREFIX: &str = "headwater-fetch-";

/// The file inside a temporary directory that the fetch locks while the
/// directory lives.
const LOCK: &str = ".lock";

/// The name the lock file has until the fetch holds its lock. A sweep opens
/// [`LOCK`] and never this name, so it never meets a lock file that is not
/// locked yet.
const UNLOCKED: &str = ".lock.new";

/// The directory inside a temporary directory that holds the artifact, kept
/// apart from [`LOCK`] so that the artifact `vendor` reads holds no file the
/// fetch added.
const ARTIFACT: &str = "artifact";

/// How long the drop of a [`Fetched`] waits between two attempts to remove
/// its directory.
const REMOVE_PAUSE: Duration = Duration::from_millis(50);

/// How many times that drop waits, which is one second in all. On Windows a
/// scanner or an indexer can hold a file of the directory for a moment, and
/// the removal is refused for as long as it does.
const REMOVE_PAUSES: u32 = 20;

/// Whether a command-line argument names a location rather than a directory.
/// A directory whose name begins `http://` or `https://` is not a case this
/// verb serves, and `./https:/...` still reaches it as a path.
#[must_use]
pub fn is_location(argument: &str) -> bool {
    scheme(argument).is_some()
}

/// The scheme of `location` when it is `http` or `https`, in lower case. A
/// scheme is case-insensitive, so `HTTPS://` is a location and not a path.
fn scheme(location: &str) -> Option<&'static str> {
    let (scheme, _) = location.split_once("://")?;
    if scheme.eq_ignore_ascii_case("https") {
        Some("https")
    } else if scheme.eq_ignore_ascii_case("http") {
        Some("http")
    } else {
        None
    }
}

/// Whether a request may go to `location`. A fetch that began over https
/// stays on https for every hop, and plain http reaches only this machine,
/// whichever hop names it. This is the one gate, read at the first request
/// and again at every redirect. [`fetch`] sends a plain-http hop without a
/// proxy, so that no proxy in the environment carries it to another machine.
fn allowed(started_https: bool, location: &str) -> bool {
    match scheme(location) {
        Some("https") => true,
        Some("http") => !started_https && loopback(host(location)),
        _ => false,
    }
}

/// The absolute URL a `Location` header names, read against the URL that
/// answered with it.
fn resolve(base: &str, target: &str) -> String {
    if scheme(target).is_some() {
        return target.to_string();
    }
    let (base_scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    if let Some(network) = target.strip_prefix("//") {
        return format!("{base_scheme}://{network}");
    }
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let origin = &base[..base_scheme.len() + 3 + authority_end];
    if target.starts_with('/') {
        return format!("{origin}{target}");
    }
    let path = &rest[authority_end..];
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let directory = path.rfind('/').map_or("/", |at| &path[..=at]);
    format!("{origin}{directory}{target}")
}

/// Why a fetch did not produce a directory. Each variant carries the one
/// sentence a person reads.
#[derive(Debug)]
pub enum Error {
    /// The location is not `https://`, and not `http://` to a loopback host.
    Scheme(String),
    /// The request failed, or the server answered with an error status.
    Transport(String),
    /// The body is not a zip this crate can unpack.
    Archive(String),
    /// The temporary directory could not be made or written.
    Io(String),
    /// The environment gives a credential that this crate cannot use.
    Credential(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheme(text)
            | Self::Transport(text)
            | Self::Archive(text)
            | Self::Io(text)
            | Self::Credential(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for Error {}

/// An unpacked artifact in a temporary directory, removed when this drops.
/// The directory holds the artifact under [`ARTIFACT`] and a [`LOCK`] file
/// that `lock` holds locked, so that a sweep leaves the directory alone.
#[derive(Debug)]
pub struct Fetched {
    dir: PathBuf,
    artifact: PathBuf,
    source: String,
    lock: Option<std::fs::File>,
}

impl Fetched {
    /// The directory that holds the artifact, as `vendor` reads it.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.artifact
    }

    /// The location the artifact came from, as [`shown`] gives it.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }
}

impl Drop for Fetched {
    fn drop(&mut self) {
        remove(&self.dir, self.lock.take(), REMOVE_PAUSES);
    }
}

/// Remove `dir`, the directory that one [`Fetched`] created, and wait up to
/// `pauses` times [`REMOVE_PAUSE`] for another process to let go of it.
///
/// The first attempt runs with `lock` still held, so that the [`sweep`] of
/// another fetch leaves the directory alone. Two removals of one directory
/// make each other fail on Windows. The lock file opens with its deletion
/// shared, so NTFS removes it while it is open. A filesystem that does not
/// is why the later attempts run with the lock closed.
///
/// When every attempt fails, the directory stays and nothing says so, because
/// a cleanup must never stop a vendor. Where the artifact is what stays, the
/// lock file stays too, and the next fetch sweeps the directory.
fn remove(dir: &Path, lock: Option<std::fs::File>, pauses: u32) {
    if removed(dir) {
        return;
    }
    drop(lock);
    for _ in 0..pauses {
        std::thread::sleep(REMOVE_PAUSE);
        if removed(dir) {
            return;
        }
    }
}

/// One attempt to remove `dir`, and whether it is gone. The artifact goes
/// first, so that an attempt which fails there leaves the [`LOCK`] file that a
/// later sweep needs to find the directory. Only the drop of a [`Fetched`]
/// calls this, on the directory it made. The path of the artifact goes through
/// `dir`, so for a directory of another user a link in its place is followed.
fn removed(dir: &Path) -> bool {
    let artifact = dir.join(ARTIFACT);
    let _ = std::fs::remove_dir_all(&artifact);
    if !artifact.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
    !dir.exists()
}

/// The host of an `http://` or `https://` URL, without userinfo or port.
fn host(location: &str) -> &str {
    let rest = location
        .split_once("://")
        .map_or(location, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let authority = authority.rsplit_once('@').map_or(authority, |(_, a)| a);
    if let Some(bracketed) = authority.strip_prefix('[') {
        return bracketed.split(']').next().unwrap_or(bracketed);
    }
    authority.split(':').next().unwrap_or(authority)
}

/// Whether `host` names this machine. A host name has no letter case, so
/// `LOCALHOST` is the name `localhost`.
fn loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host == "::1"
        || host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// What one request answered: a redirect to the target its `Location` header
/// names, as written, or the response to read.
enum Hop<T> {
    Redirect(String),
    Done(T),
}

/// Request `location` through `call`, following redirects. Every hop, the
/// first included, goes through [`allowed`] with the scheme the fetch began
/// on, so a redirect can neither turn an https fetch into plain http nor send
/// plain http off this machine. More than [`MAX_REDIRECTS`] redirects is a
/// refusal, and the target past the cap is never requested.
fn follow<T>(
    location: &str,
    mut call: impl FnMut(&str) -> Result<Hop<T>, Error>,
) -> Result<T, Error> {
    let started_https = scheme(location) == Some("https");
    let named = shown(location);
    let mut at = location.to_string();
    let mut hops = 0;
    loop {
        if !allowed(started_https, &at) {
            return Err(Error::Scheme(if at == location {
                format!(
                    "{named} is not an https:// location. This verb fetches over https only, \
                     and plain http:// only from this machine"
                )
            } else {
                format!(
                    "{named} redirected to {}, which this verb does not fetch. A fetch that \
                     began over https stays on https, and plain http:// reaches only this machine",
                    shown(&at)
                )
            }));
        }
        match call(&at)? {
            Hop::Done(answer) => return Ok(answer),
            Hop::Redirect(next) => {
                hops += 1;
                if hops > MAX_REDIRECTS {
                    return Err(Error::Transport(format!(
                        "{named} redirected more than {MAX_REDIRECTS} times"
                    )));
                }
                at = resolve(&at, &next);
            }
        }
    }
}

/// Download the artifact zip at `location` and unpack it into a new temporary
/// directory. The first request carries `credential` where it goes to the
/// origin that the credential is bound to, and no other request carries it.
///
/// # Errors
///
/// [`Error::Scheme`] for a location that is neither `https://` nor `http://`
/// to a loopback host, [`Error::Transport`] for a failed request or an error
/// status, [`Error::Archive`] for a body that is not a readable zip, and
/// [`Error::Io`] when the directory cannot be written.
pub fn fetch(location: &str, credential: Option<&Credential>) -> Result<Fetched, Error> {
    sweep(&std::env::temp_dir());
    fetch_within(location, credential, CONNECT_TIMEOUT, TOTAL_TIMEOUT)
}

/// Read the body at `location` and return its bytes, which is at most
/// [`TEXT_LIMIT`] of them. It unpacks nothing and writes no file.
///
/// [HW-DR-0187](../../../../docs/decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md)
/// lets `headwater releases` read the release index this way. The request is
/// the request of [`fetch`]: the same gate at every hop, the same two time
/// bounds and the same redirect cap. It carries no credential, because the
/// index is public, so this function takes none.
///
/// # Errors
///
/// [`Error::Scheme`] for a location that is neither `https://` nor `http://`
/// to a loopback host, and [`Error::Transport`] for a failed request, an
/// error status, or a body past the bound.
pub fn fetch_bytes(location: &str) -> Result<Vec<u8>, Error> {
    // `ureq` refuses a body that reaches its limit, so the limit is one past
    // the most this reads.
    body_within(
        location,
        None,
        CONNECT_TIMEOUT,
        TOTAL_TIMEOUT,
        TEXT_LIMIT + 1,
    )
}

/// The sentence for a request that `ureq` gave up on. A timeout names the
/// bound it met, so that a person can tell a slow server from a refusal.
fn transport(at: &str, error: &ureq::Error, connect: Duration, total: Duration) -> Error {
    let named = shown(at);
    match error {
        ureq::Error::Timeout(ureq::Timeout::Connect | ureq::Timeout::Resolve) => {
            Error::Transport(format!(
                "fetching {named} timed out: the connection did not open within {} s",
                connect.as_secs_f64()
            ))
        }
        ureq::Error::Timeout(_) => Error::Transport(format!(
            "fetching {named} timed out after {} s, the most one fetch takes with its redirects \
             and its body",
            total.as_secs_f64()
        )),
        other => Error::Transport(format!("fetching {named} failed: {other}")),
    }
}

/// The sentence for an address that the client cannot connect to as written.
fn unreadable(at: &str) -> Error {
    Error::Transport(format!(
        "{} is not an address this verb can read, so no request was sent to it",
        shown(at)
    ))
}

/// The sentence for a 401 or a 403. It says what the request carried, and not
/// whether the value was right, because the status does not say that.
fn denied(at: &str, status: u16, carried: bool) -> Error {
    Error::Transport(format!(
        "fetching {} failed: the server answered {status}. This request {} the credential of \
         `{AUTHORIZATION}`. This verb sends it only with the first request, and only to the \
         origin that `{ORIGIN}` names",
        shown(at),
        if carried { "carried" } else { "did not carry" }
    ))
}

/// The two clients of a fetch: one that honors the proxy the environment
/// names, for https, and one that never uses a proxy, for plain http. Each
/// follows no redirect itself and bounds a connection by `connect`.
fn agents(connect: Duration) -> (ureq::Agent, ureq::Agent) {
    let proxied: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_connect(Some(connect))
        .build()
        .into();
    let direct: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_connect(Some(connect))
        .proxy(None)
        .build()
        .into();
    (proxied, direct)
}

/// [`fetch`] with the two bounds as arguments, so that a test can hold them
/// with a bound of a second rather than the shipped one.
fn fetch_within(
    location: &str,
    credential: Option<&Credential>,
    connect: Duration,
    total: Duration,
) -> Result<Fetched, Error> {
    let named = shown(location);
    let body = body_within(location, credential, connect, total, LIMIT)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(body)).map_err(|error| {
        Error::Archive(format!(
            "{named} did not answer with a zip archive: {error}"
        ))
    })?;
    let mut fetched = scratch()?;
    unpack(
        &mut archive,
        &fetched.artifact,
        UNPACKED_LIMIT,
        UNPACKED_MEMBERS,
        &named,
    )?;
    fetched.source = named;
    Ok(fetched)
}

/// The body that `location` answers with after its redirects, refused when it
/// holds `limit` bytes or more, which is where `ureq` draws its limit. It is the one request of this crate: [`fetch`] unpacks what
/// it returns, and [`fetch_bytes`] hands it back.
fn body_within(
    location: &str,
    credential: Option<&Credential>,
    connect: Duration,
    total: Duration,
    limit: u64,
) -> Result<Vec<u8>, Error> {
    let named = shown(location);
    let deadline = Instant::now() + total;
    // The client follows no redirect itself. `follow` reads each hop and puts
    // it through the same gate as the first request.
    //
    // An https hop honors the proxy the environment names, because TLS still
    // authenticates the named host through the tunnel. A plain-http hop never
    // goes through a proxy: `allowed` admits it only for a loopback host, and
    // a proxy would decide for itself what that host means (#1113).
    //
    // Each request gets the time left before `deadline` as its own global
    // bound, which in ureq 3 runs from the request to the last byte of its
    // body, so the last hop's bound also holds the body read below.
    //
    // The credential goes on the one request and never on an agent, and the
    // first request takes it out of `unsent` whether it is sent or not. So no
    // redirected request can carry it (HW-DR-0184).
    let (proxied, direct) = agents(connect);
    let mut unsent = credential;
    let mut response = follow(location, |at| {
        // Parsed once: the client connects with the same value whose origin
        // is compared.
        let address: ureq::http::Uri = at.parse().map_err(|_| unreadable(at))?;
        let origin = Origin::of(&address).ok_or_else(|| unreadable(at))?;
        let value = unsent
            .take()
            .and_then(|credential| credential.value_for(&origin));
        let carried = value.is_some();
        let agent = if scheme(at) == Some("http") {
            &direct
        } else {
            &proxied
        };
        // A spent bound is zero, and ureq refuses a zero bound before it sends
        // the request, which `a_spent_bound_refuses_before_the_next_request`
        // holds.
        let remaining = deadline.saturating_duration_since(Instant::now());
        let mut request = agent.get(address);
        if let Some(value) = value {
            request = request.header(ureq::http::header::AUTHORIZATION, value);
        }
        let response = request
            .config()
            .timeout_global(Some(remaining))
            .build()
            .call()
            .map_err(|error| match error {
                ureq::Error::StatusCode(status @ (401 | 403)) => denied(at, status, carried),
                error => transport(at, &error, connect, total),
            })?;
        if !response.status().is_redirection() {
            return Ok(Hop::Done(response));
        }
        let next = response
            .headers()
            .get("location")
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| {
                Error::Transport(format!(
                    "{} answered with a redirect and no location",
                    shown(at)
                ))
            })?;
        Ok(Hop::Redirect(next.to_string()))
    })?;
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => transport(location, &error, connect, total),
            other => Error::Transport(format!("reading {named} failed: {other}")),
        })
}

/// Whether a member's raw name opens at a root (`/` or `\`, which also opens
/// a UNC or verbatim prefix) or at a drive (`C:`). zip 5's `enclosed_name`
/// refused a rooted name. zip 9's strips the root and keeps the rest, so this
/// check keeps the refusal that a published artifact was held to before.
fn names_a_root(raw: &[u8]) -> bool {
    match raw {
        [b'/' | b'\\', ..] => true,
        [drive, b':', ..] => drive.is_ascii_alphabetic(),
        _ => false,
    }
}

/// Unpack `archive` into `dir`, refusing once more than `bound` bytes would
/// be written, so that at most `bound` bytes reach the disk, and refusing an
/// archive of more than `count` members, directory entries included, before
/// any member is written. The sizes an archive declares are read first, as a cheap
/// refusal, and then the bound is held again on the bytes written, because a
/// header can lie and an archive whose members use a data descriptor declares
/// no total at all. The reader (zip 9.0.2 and later) also refuses a member
/// that grows past the size it declares; this count is kept for each case
/// that check misses, the undeclared total among them.
/// A member whose name leaves `dir`, and a symbolic link, are refused: a
/// published artifact has neither. A name that opens at a root or a drive is
/// refused too, by [`names_a_root`], because zip 9 strips that root and would
/// write the member inside `dir`. A name that holds a `:` anywhere else is
/// refused on every platform. On NTFS, `ab:c.bin` names the stream `c.bin` of
/// the file `ab`, so the member would write no file of its name, and an
/// artifact unpacks to the same files on every host or it is refused. Whatever was written before a refusal is
/// removed by the caller's [`Fetched`] when it drops.
fn unpack<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    dir: &Path,
    bound: u64,
    count: usize,
    location: &str,
) -> Result<(), Error> {
    let too_large = || {
        Error::Archive(format!(
            "the archive at {location} unpacks to more than {bound} bytes, the most this verb \
             writes"
        ))
    };
    let broken = |error: &dyn fmt::Display| {
        Error::Archive(format!(
            "the archive at {location} does not unpack: {error}"
        ))
    };
    let io = |path: &Path, error: std::io::Error| {
        Error::Io(format!("{} could not be written: {error}", path.display()))
    };
    if archive
        .decompressed_size()
        .is_some_and(|declared| declared > u128::from(bound))
    {
        return Err(too_large());
    }
    if archive.len() > count {
        return Err(Error::Archive(format!(
            "the archive at {location} holds more than {count} members, the most this verb \
             unpacks"
        )));
    }
    let mut written: u64 = 0;
    for index in 0..archive.len() {
        let mut member = archive.by_index(index).map_err(|error| broken(&error))?;
        let enclosed = if names_a_root(member.name_raw()) {
            None
        } else {
            member.enclosed_name()
        };
        let Some(name) = enclosed else {
            return Err(broken(&format!(
                "the member {} names a path outside the directory",
                String::from_utf8_lossy(member.name_raw())
            )));
        };
        if member.name_raw().contains(&b':') {
            return Err(broken(&format!(
                "the member {} holds a `:`, which on Windows names a stream of a file and \
                 not a file",
                String::from_utf8_lossy(member.name_raw())
            )));
        }
        let path = dir.join(name);
        if member.is_symlink() {
            return Err(broken(&format!(
                "the member {} is a symbolic link",
                String::from_utf8_lossy(member.name_raw())
            )));
        }
        if member.is_dir() {
            std::fs::create_dir_all(&path).map_err(|error| io(&path, error))?;
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| io(parent, error))?;
        }
        let mut file = std::fs::File::create(&path).map_err(|error| io(&path, error))?;
        let remaining = bound - written;
        let copied = std::io::copy(&mut std::io::Read::take(&mut member, remaining), &mut file)
            .map_err(|error| broken(&error))?;
        // Probe one more byte into a buffer and not into the file, so that a
        // member which overruns is refused with at most `bound` bytes written.
        let mut probe = [0_u8; 1];
        if std::io::Read::read(&mut member, &mut probe).map_err(|error| broken(&error))? > 0 {
            return Err(too_large());
        }
        written += copied;
    }
    Ok(())
}

/// A new temporary directory under the system temporary directory, holding
/// a locked [`LOCK`] file and an empty [`ARTIFACT`] directory. The name
/// carries the process id, the time and a counter, because `cargo test` runs
/// cases as threads of one process and a name keyed on the process alone races.
fn scratch() -> Result<Fetched, Error> {
    scratch_in(&std::env::temp_dir())
}

/// [`scratch`], under `temp`.
fn scratch_in(temp: &Path) -> Result<Fetched, Error> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let dir = temp.join(format!(
        "{SCRATCH_PREFIX}{}-{nanos}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let made = |path: &Path, error: std::io::Error| {
        Error::Io(format!("{} could not be made: {error}", path.display()))
    };
    std::fs::create_dir(&dir).map_err(|error| made(&dir, error))?;
    // From here on the directory is removed by the drop of `Fetched`.
    let mut fetched = Fetched {
        artifact: dir.join(ARTIFACT),
        dir,
        source: String::new(),
        lock: None,
    };
    let path = fetched.dir.join(UNLOCKED);
    let lock = std::fs::File::create(&path).map_err(|error| made(&path, error))?;
    lock.lock().map_err(|error| made(&path, error))?;
    // The lock belongs to the open file and not to its name, so it holds
    // across the rename, and `LOCK` exists only once it is locked.
    std::fs::rename(&path, fetched.dir.join(LOCK)).map_err(|error| made(&path, error))?;
    fetched.lock = Some(lock);
    std::fs::create_dir(&fetched.artifact).map_err(|error| made(&fetched.artifact, error))?;
    Ok(fetched)
}

/// Remove every temporary directory under `temp` that a fetch made and that
/// no live fetch can hold. There are two such states:
///
/// - The [`LOCK`] file opens and its lock can be taken, so the process that
///   made the directory is gone.
/// - There is no [`LOCK`] file and there is an [`ARTIFACT`] directory. A fetch
///   makes the artifact after its lock file has that name, and [`removed`]
///   takes the artifact first, so no live fetch has this state. A sweep can
///   leave it, because it removes the entries in the order of the listing and
///   can stop after the lock file.
///
/// A directory with neither is left, because a fetch that has made the
/// directory and not yet locked it looks the same. So a removal that stops at
/// its last step can leave an empty directory. A directory whose [`LOCK`] file
/// does not open for another reason is left too. A link is left, and so is
/// what it points to. A sweep reports nothing and refuses nothing, because a
/// cleanup must never stop a vendor.
fn sweep(temp: &Path) {
    let Ok(entries) = std::fs::read_dir(temp) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name
            .to_str()
            .is_some_and(|name| name.starts_with(SCRATCH_PREFIX))
        {
            continue;
        }
        // The type of the entry itself, so a link to a directory is not one.
        // A fetch never makes its directory as a link, so a link of this name
        // is not the sweep's to remove.
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let dir = entry.path();
        // This read comes before the one of the lock file. In the other order
        // a fetch could name its lock file and make its artifact between the
        // two, and the sweep would remove the directory of a live fetch.
        let has_artifact =
            std::fs::symlink_metadata(dir.join(ARTIFACT)).is_ok_and(|artifact| artifact.is_dir());
        let dead = match std::fs::File::open(dir.join(LOCK)) {
            // The lock file closes here, because a filesystem can refuse to
            // remove an open file.
            Ok(lock) => lock.try_lock().is_ok(),
            Err(error) => has_artifact && error.kind() == std::io::ErrorKind::NotFound,
        };
        if dead {
            // Not `removed`, whose path to the artifact goes through `dir`.
            // Another user can have put a link there by now, and this call
            // removes at most that link, and never anything behind it. The sticky
            // bit of a shared directory can refuse the removal of the link.
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_is_read_past_userinfo_port_and_path() {
        assert_eq!(host("http://127.0.0.1:8080/x.zip"), "127.0.0.1");
        assert_eq!(host("https://u:p@example.org/a"), "example.org");
        assert_eq!(host("http://[::1]:9/a"), "::1");
        assert_eq!(host("http://localhost"), "localhost");
    }

    #[test]
    fn an_https_fetch_stays_on_https_at_every_hop() {
        assert!(allowed(true, "https://objects.example.org/x.zip"));
        assert!(!allowed(true, "http://127.0.0.1/x.zip"));
        assert!(!allowed(true, "http://example.org/x.zip"));
    }

    #[test]
    fn plain_http_reaches_only_this_machine_at_every_hop() {
        assert!(allowed(false, "http://127.0.0.1:9/x.zip"));
        assert!(allowed(false, "https://example.org/x.zip"));
        assert!(!allowed(false, "http://example.org/x.zip"));
        assert!(!allowed(false, "ftp://127.0.0.1/x.zip"));
    }

    #[test]
    fn a_scheme_is_read_in_any_case() {
        assert!(is_location("HTTPS://example.org/x.zip"));
        assert!(is_location("Http://127.0.0.1/x.zip"));
        assert!(!is_location("./https:/x"));
        assert!(allowed(true, "HTTPS://example.org/x.zip"));
    }

    #[test]
    fn a_redirect_target_is_read_against_the_url_that_sent_it() {
        let base = "http://127.0.0.1:8/a/b/moved?x=1";
        assert_eq!(resolve(base, "/x.zip"), "http://127.0.0.1:8/x.zip");
        assert_eq!(resolve(base, "x.zip"), "http://127.0.0.1:8/a/b/x.zip");
        assert_eq!(resolve(base, "//h.org/y"), "http://h.org/y");
        assert_eq!(resolve(base, "https://h.org/y"), "https://h.org/y");
        assert_eq!(resolve("http://h:1", "/x"), "http://h:1/x");
    }

    #[test]
    fn plain_http_is_refused_unless_the_host_is_this_machine() {
        let refused = fetch("http://example.org/x.zip", None).unwrap_err();
        assert!(matches!(refused, Error::Scheme(_)), "{refused}");
        let refused = fetch("ftp://127.0.0.1/x.zip", None).unwrap_err();
        assert!(matches!(refused, Error::Scheme(_)), "{refused}");
        assert!(loopback("127.0.0.1") && loopback("::1") && !loopback("10.0.0.1"));
        assert!(loopback("localhost") && loopback("LOCALHOST") && loopback("LocalHost"));
        assert!(!loopback("localhost.example") && !loopback("LOCALHOST.example"));
        assert!(!loopback("notlocalhost") && !loopback("local"));
        assert!(allowed(false, "HTTP://LOCALHOST:1/x.zip"));
        assert!(allowed(false, "http://LocalHost:1/x.zip"));
        assert!(!allowed(true, "HTTP://LOCALHOST:1/x.zip"));
        assert!(!allowed(false, "HTTP://LOCALHOST.example/x.zip"));
        assert!(!allowed(false, "http://notlocalhost/x.zip"));
    }

    /// Drive [`follow`] from `location` over a transport that answers each
    /// URL with `answer`, and return the result with every URL requested.
    fn followed(
        location: &str,
        mut answer: impl FnMut(usize, &str) -> Hop<()>,
    ) -> (Result<(), Error>, Vec<String>) {
        let mut asked = Vec::new();
        let result = follow(location, |at| {
            asked.push(at.to_string());
            Ok(answer(asked.len(), at))
        });
        (result, asked)
    }

    /// A transport that redirects `count` times, `/0` to `/1` and on, and
    /// then answers.
    fn chain(count: usize) -> impl FnMut(usize, &str) -> Hop<()> {
        move |request, _| {
            if request <= count {
                Hop::Redirect(format!("/{request}"))
            } else {
                Hop::Done(())
            }
        }
    }

    #[test]
    fn exactly_max_redirects_are_followed() {
        let (result, asked) = followed("http://127.0.0.1:9/0", chain(10));
        result.unwrap();
        assert_eq!(asked.len(), 11, "{asked:?}");
        assert_eq!(asked.last().unwrap(), "http://127.0.0.1:9/10");
    }

    #[test]
    fn one_redirect_past_max_redirects_is_refused_and_not_requested() {
        let (result, asked) = followed("http://127.0.0.1:9/0", chain(11));
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Transport(_)), "{refused}");
        assert!(
            refused
                .to_string()
                .contains("redirected more than 10 times"),
            "{refused}"
        );
        assert_eq!(
            asked.len(),
            11,
            "the first request and ten redirects: {asked:?}"
        );
    }

    #[test]
    fn a_fetch_that_began_on_https_is_not_redirected_to_loopback_http() {
        let (result, asked) = followed("https://objects.example.org/x.zip", |_, _| {
            Hop::Redirect("http://127.0.0.1/x.zip".to_string())
        });
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Scheme(_)), "{refused}");
        assert!(
            refused.to_string().contains("http://127.0.0.1/x.zip"),
            "{refused}"
        );
        assert_eq!(asked, ["https://objects.example.org/x.zip"]);
    }

    /// A deflate zip with one member, `zeros.bin`, of `len` zero bytes.
    fn zeros(len: usize) -> Vec<u8> {
        members(&[("zeros.bin", len)])
    }

    /// A deflate zip with one member of zero bytes for each name and length.
    fn members(files: &[(&str, usize)]) -> Vec<u8> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, len) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(&vec![0_u8; *len]).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// Rewrite the `uncompressed_size` of every member to `size`, in the local
    /// header (22 bytes after `PK\x03\x04`) and in the central directory (24
    /// bytes after `PK\x01\x02`), so the archive declares less than it holds.
    fn lie_about_the_size(mut bytes: Vec<u8>, size: u32) -> Vec<u8> {
        let (mut local, mut central) = (0, 0);
        for at in 0..bytes.len().saturating_sub(4) {
            let offset = match &bytes[at..at + 4] {
                b"PK\x03\x04" => {
                    local += 1;
                    22
                }
                b"PK\x01\x02" => {
                    central += 1;
                    24
                }
                _ => continue,
            };
            bytes[at + offset..at + offset + 4].copy_from_slice(&size.to_le_bytes());
        }
        assert!(local > 0, "no local header was found");
        assert_eq!(local, central, "a central record for each local header");
        bytes
    }

    fn unpacked(bytes: Vec<u8>, bound: u64) -> (Result<(), Error>, Fetched) {
        unpacked_counted(bytes, bound, UNPACKED_MEMBERS)
    }

    fn unpacked_counted(bytes: Vec<u8>, bound: u64, count: usize) -> (Result<(), Error>, Fetched) {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let fetched = scratch().unwrap();
        let result = unpack(&mut archive, fetched.path(), bound, count, "test.zip");
        (result, fetched)
    }

    #[test]
    fn an_archive_that_unpacks_past_the_bound_is_refused() {
        let (result, _fetched) = unpacked(zeros(1025), 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        assert!(refused.to_string().contains("1024"), "{refused}");
        assert!(refused.to_string().contains("test.zip"), "{refused}");
    }

    #[test]
    fn an_archive_that_unpacks_to_the_bound_is_accepted() {
        let (result, fetched) = unpacked(zeros(1024), 1024);
        result.unwrap();
        let written = std::fs::metadata(fetched.path().join("zeros.bin")).unwrap();
        assert_eq!(written.len(), 1024);
    }

    /// Set the data-descriptor flag (bit 3 of the general-purpose flags) on
    /// every member, in the local header (6 bytes after `PK\x03\x04`) and in
    /// the central directory (8 bytes after `PK\x01\x02`). The sizes stay
    /// honest, but the archive no longer declares a total it unpacks to.
    fn without_a_declared_total(mut bytes: Vec<u8>) -> Vec<u8> {
        let (mut local, mut central) = (0, 0);
        for at in 0..bytes.len().saturating_sub(4) {
            let offset = match &bytes[at..at + 4] {
                b"PK\x03\x04" => {
                    local += 1;
                    6
                }
                b"PK\x01\x02" => {
                    central += 1;
                    8
                }
                _ => continue,
            };
            bytes[at + offset] |= 0b1000;
        }
        assert!(local > 0, "no local header was found");
        assert_eq!(local, central, "a central record for each local header");
        bytes
    }

    /// The bytes written under `dir`, summed over every file below it. The
    /// cases below hold that this is at most the bound when `unpack` refuses:
    /// it probes for a byte past what remains without writing that byte, and
    /// the caller's [`Fetched`] removes the directory when it drops.
    fn bytes_under(dir: &Path) -> u64 {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    bytes_under(&entry.path())
                } else {
                    entry.metadata().unwrap().len()
                }
            })
            .sum()
    }

    #[test]
    fn the_bound_holds_on_the_bytes_written_when_the_header_lies() {
        let (result, fetched) = unpacked(lie_about_the_size(zeros(1025), 10), 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        assert!(refused.to_string().contains("test.zip"), "{refused}");
        // Since zip 9.0.2 the reader refuses a member that grows past its
        // declared size, so either layer can raise this. What holds whichever
        // one fires is that no more than the bound reaches the disk.
        assert!(bytes_under(fetched.path()) <= 1024);
    }

    #[test]
    fn the_bound_holds_across_members_and_not_for_each_one() {
        // Each member is under the bound and declares 10 bytes, so neither
        // the declared total nor any one member meets it. The 1,200 bytes the
        // two hold together do.
        let lying = lie_about_the_size(members(&[("a.bin", 600), ("b.bin", 600)]), 10);
        let (result, fetched) = unpacked(lying, 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        assert!(refused.to_string().contains("test.zip"), "{refused}");
        assert!(bytes_under(fetched.path()) <= 1024);
    }

    #[test]
    fn the_bound_holds_on_the_bytes_written_when_no_total_is_declared() {
        // A member with a data descriptor leaves the archive with no declared
        // total, so the cheap refusal does not run, and each member is within
        // the size it declares, so the reader raises nothing. Only this
        // engine's own count of the bytes written refuses the 1,200 bytes.
        let streamed = without_a_declared_total(members(&[("a.bin", 600), ("b.bin", 600)]));
        let (result, fetched) = unpacked(streamed, 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        assert!(
            refused.to_string().contains("more than 1024 bytes"),
            "{refused}"
        );
        // The first member reached the disk whole, so the refusal came from
        // the count and not from the declared sizes, which refuse first.
        let first = std::fs::metadata(fetched.path().join("a.bin")).unwrap();
        assert_eq!(first.len(), 600);
        assert!(bytes_under(fetched.path()) <= 1024);
    }

    #[test]
    fn the_count_runs_over_every_member_and_not_the_last_one() {
        // Any two of these members are within the bound, so a count that
        // kept only the last member's bytes would accept all three.
        let streamed =
            without_a_declared_total(members(&[("a.bin", 400), ("b.bin", 400), ("c.bin", 400)]));
        let (result, fetched) = unpacked(streamed, 1024);
        let refused = result.unwrap_err();
        assert!(
            refused.to_string().contains("more than 1024 bytes"),
            "{refused}"
        );
        for name in ["a.bin", "b.bin"] {
            let whole = std::fs::metadata(fetched.path().join(name)).unwrap();
            assert_eq!(whole.len(), 400, "{name}");
        }
        assert!(bytes_under(fetched.path()) <= 1024);
    }

    #[test]
    fn the_bytes_written_when_the_count_refuses_are_at_most_the_bound() {
        // 1,025 bytes in all and no declared total, so only the count of the
        // bytes written refuses, inside the second member. One byte past the
        // bound must never reach the disk.
        let streamed = without_a_declared_total(members(&[("a.bin", 600), ("b.bin", 425)]));
        let (result, fetched) = unpacked(streamed, 1024);
        let refused = result.unwrap_err();
        assert!(
            refused.to_string().contains("more than 1024 bytes"),
            "{refused}"
        );
        assert!(bytes_under(fetched.path()) <= 1024);
    }

    #[test]
    fn a_member_that_is_a_symbolic_link_is_refused_and_not_written() {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer.add_symlink("link", "target", options).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        let (result, fetched) = unpacked(bytes, 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        let message = refused.to_string();
        assert!(message.contains("link"), "{message}");
        assert!(message.contains("symbolic link"), "{message}");
        assert_eq!(bytes_under(fetched.path()), 0);
        assert!(!fetched.path().join("link").exists());
    }

    /// `count` empty members named `m0.bin`, `m1.bin` and on.
    fn empty_members(count: usize) -> Vec<u8> {
        let names: Vec<String> = (0..count).map(|at| format!("m{at}.bin")).collect();
        let files: Vec<(&str, usize)> = names.iter().map(|name| (name.as_str(), 0)).collect();
        members(&files)
    }

    #[test]
    fn an_archive_with_one_member_past_the_count_is_refused_before_a_member_is_written() {
        let (result, fetched) = unpacked_counted(empty_members(9), 1024, 8);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        let message = refused.to_string();
        assert!(message.contains("test.zip"), "{message}");
        assert!(message.contains("more than 8 members"), "{message}");
        let written: Vec<_> = std::fs::read_dir(fetched.path()).unwrap().collect();
        assert!(
            written.is_empty(),
            "written before the refusal: {written:?}"
        );
    }

    #[test]
    fn an_archive_with_exactly_the_count_of_members_is_accepted() {
        let (result, fetched) = unpacked_counted(empty_members(8), 1024, 8);
        result.unwrap();
        assert_eq!(std::fs::read_dir(fetched.path()).unwrap().count(), 8);
    }

    #[test]
    fn a_member_that_names_a_path_outside_the_directory_is_refused_by_its_name() {
        let (result, fetched) = unpacked(members(&[("../evil.bin", 3)]), 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        let message = refused.to_string();
        assert!(message.contains("../evil.bin"), "{message}");
        assert!(message.contains("outside the directory"), "{message}");
        assert_eq!(bytes_under(fetched.path()), 0);
    }

    #[test]
    fn a_member_that_names_a_root_or_a_drive_is_refused_and_not_written_inside() {
        // zip 9 strips a leading root, so without the check these would unpack
        // inside the directory where zip 5 refused them.
        for name in [
            "/tmp/vx-abs.bin",
            "\\tmp\\vx-abs.bin",
            "C:vx-abs.bin",
            "c:/vx.bin",
        ] {
            let (result, fetched) = unpacked(members(&[(name, 3)]), 1024);
            let refused = result.unwrap_err();
            let message = refused.to_string();
            assert!(message.contains(name), "{name}: {message}");
            assert!(
                message.contains("outside the directory"),
                "{name}: {message}"
            );
            assert_eq!(bytes_under(fetched.path()), 0, "{name}");
        }
    }

    /// A colon that opens no drive is refused too, on every platform. On NTFS
    /// `ab:c.bin` writes the stream `c.bin` of a file `ab`, so the member
    /// would unpack to no file of its name (#1601).
    #[test]
    fn a_member_whose_name_holds_a_colon_is_refused_and_not_written_as_a_stream() {
        for name in ["ab:c.bin", "1:x.bin", "dir/ab:c.bin", "ab.bin:"] {
            let (result, fetched) = unpacked(members(&[(name, 3)]), 1024);
            let refused = result.unwrap_err();
            assert!(matches!(refused, Error::Archive(_)), "{name}: {refused}");
            let message = refused.to_string();
            assert!(message.contains(name), "{name}: {message}");
            assert!(message.contains("holds a `:`"), "{name}: {message}");
            assert_eq!(bytes_under(fetched.path()), 0, "{name}");
        }
        // The same members with no colon unpack.
        let (result, fetched) = unpacked(members(&[("abc.bin", 3), ("1x.bin", 3)]), 1024);
        result.unwrap();
        assert_eq!(bytes_under(fetched.path()), 6);
    }

    #[test]
    fn a_declared_size_past_the_bound_is_refused_before_a_byte_is_written() {
        let (result, fetched) = unpacked(zeros(1025), 1024);
        let refused = result.unwrap_err();
        assert!(matches!(refused, Error::Archive(_)), "{refused}");
        let written: Vec<_> = std::fs::read_dir(fetched.path()).unwrap().collect();
        assert!(
            written.is_empty(),
            "written before the refusal: {written:?}"
        );
    }

    /// A new, empty directory for one case, keyed on the case and a counter.
    fn temp(label: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hw-fetch-test-{label}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// #1971: a sweep removes the directory a dead fetch left and keeps the
    /// two it cannot prove dead.
    #[test]
    fn a_sweep_removes_an_unlocked_directory_and_keeps_a_locked_one_and_one_with_no_lock() {
        let temp = temp("sweep");
        let dead = temp.join(format!("{SCRATCH_PREFIX}dead"));
        std::fs::create_dir_all(dead.join(ARTIFACT)).unwrap();
        std::fs::write(dead.join(LOCK), b"").unwrap();
        let live = temp.join(format!("{SCRATCH_PREFIX}live"));
        std::fs::create_dir_all(&live).unwrap();
        let held = std::fs::File::create(live.join(LOCK)).unwrap();
        held.lock().unwrap();
        let old = temp.join(format!("{SCRATCH_PREFIX}old"));
        std::fs::create_dir_all(&old).unwrap();
        let other = temp.join("somebody-else");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join(LOCK), b"").unwrap();

        sweep(&temp);

        assert!(!dead.exists(), "the directory of a dead fetch was kept");
        assert!(live.exists(), "the directory of a live fetch was removed");
        assert!(old.exists(), "a directory with no lock file was removed");
        assert!(
            other.exists(),
            "a directory the fetch never made was removed"
        );
        drop(held);
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: a removal that stopped part way can leave the artifact with no
    /// lock file. No live fetch has that state, so a later sweep removes it.
    #[test]
    fn a_sweep_finishes_a_directory_that_an_earlier_removal_left_with_no_lock() {
        let temp = temp("part");
        let part = temp.join(format!("{SCRATCH_PREFIX}part"));
        let schema = part.join(ARTIFACT).join("schema");
        std::fs::create_dir_all(&schema).unwrap();
        std::fs::write(schema.join("kinds.yml"), b"kinds: []\n").unwrap();

        sweep(&temp);

        assert!(!part.exists(), "a part-removed directory was kept");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: a fetch that has made its lock file and not yet named it
    /// [`LOCK`] has no artifact, and a sweep keeps its directory.
    #[test]
    fn a_sweep_keeps_a_directory_whose_lock_has_no_name_yet() {
        let temp = temp("unnamed");
        let starting = temp.join(format!("{SCRATCH_PREFIX}starting"));
        std::fs::create_dir_all(&starting).unwrap();
        std::fs::write(starting.join(UNLOCKED), b"").unwrap();

        sweep(&temp);

        assert!(starting.join(UNLOCKED).exists(), "a sweep removed it");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: only a lock file that is not there counts as no lock. One that
    /// does not open for another reason can be the lock of a live fetch. A
    /// link to itself is such a file, for root too.
    #[cfg(unix)]
    #[test]
    fn a_sweep_keeps_a_directory_whose_lock_does_not_open() {
        let temp = temp("unreadable");
        let dir = temp.join(format!("{SCRATCH_PREFIX}unreadable"));
        std::fs::create_dir_all(dir.join(ARTIFACT)).unwrap();
        std::os::unix::fs::symlink(LOCK, dir.join(LOCK)).unwrap();

        sweep(&temp);

        assert!(dir.join(ARTIFACT).exists(), "a sweep removed it");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: a fetch never makes its directory as a link, so a sweep does not
    /// follow one, and it removes nothing in the directory behind it. That
    /// holds with no lock file there and with one that nobody holds.
    #[cfg(unix)]
    #[test]
    fn a_sweep_does_not_follow_a_link_to_a_directory() {
        let temp = temp("linked");
        for (name, locked) in [("bare", false), ("unlocked", true)] {
            let target = temp.join(name);
            std::fs::create_dir_all(target.join(ARTIFACT)).unwrap();
            std::fs::write(target.join(ARTIFACT).join("mine.txt"), b"mine").unwrap();
            if locked {
                std::fs::write(target.join(LOCK), b"").unwrap();
            }
            let link = temp.join(format!("{SCRATCH_PREFIX}{name}"));
            std::os::unix::fs::symlink(&target, &link).unwrap();
        }

        sweep(&temp);

        for name in ["bare", "unlocked"] {
            let mine = temp.join(name).join(ARTIFACT).join("mine.txt");
            assert!(mine.exists(), "{name}: a sweep removed a file of the user");
            let link = temp.join(format!("{SCRATCH_PREFIX}{name}"));
            assert!(link.is_symlink(), "{name}: a sweep removed the link");
        }
        assert!(temp.join("unlocked").join(LOCK).exists());
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: with no lock file, only an `artifact` that is a directory marks
    /// a directory of a fetch. A file or a link of that name does not.
    #[cfg(unix)]
    #[test]
    fn a_sweep_keeps_a_directory_whose_artifact_is_not_a_directory() {
        let temp = temp("not-artifact");
        let file = temp.join("file");
        std::fs::write(&file, b"").unwrap();
        let kept = |name: &str| {
            let dir = temp.join(format!("{SCRATCH_PREFIX}{name}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("mine.txt"), b"mine").unwrap();
            dir
        };
        let dirs = [kept("file"), kept("to-file"), kept("to-directory")];
        std::fs::write(dirs[0].join(ARTIFACT), b"").unwrap();
        std::os::unix::fs::symlink(&file, dirs[1].join(ARTIFACT)).unwrap();
        std::os::unix::fs::symlink(&temp, dirs[2].join(ARTIFACT)).unwrap();

        sweep(&temp);

        for dir in &dirs {
            assert!(
                dir.join("mine.txt").exists(),
                "{} was removed",
                dir.display()
            );
        }
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: another user of a shared temporary directory can put a link in
    /// the place of a directory after the sweep has read its type. The removal
    /// takes that link and nothing behind it. The lock file here is a named
    /// pipe, so that the sweep waits at its open while the case swaps the two.
    #[cfg(unix)]
    #[test]
    fn a_sweep_removes_nothing_behind_a_link_that_replaces_a_directory() {
        let temp = temp("swapped");
        let project = temp.join("project");
        std::fs::create_dir_all(project.join(ARTIFACT)).unwrap();
        let mine = project.join(ARTIFACT).join("mine.txt");
        std::fs::write(&mine, b"mine").unwrap();
        let dir = temp.join(format!("{SCRATCH_PREFIX}swapped"));
        std::fs::create_dir_all(dir.join(ARTIFACT)).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(dir.join(LOCK))
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo failed");
        let moved = temp.join("moved");

        std::thread::scope(|scope| {
            let swept = scope.spawn(|| sweep(&temp));
            std::thread::sleep(Duration::from_millis(300));
            let waited = !swept.is_finished();
            std::fs::rename(&dir, &moved).unwrap();
            std::os::unix::fs::symlink(&project, &dir).unwrap();
            // Opened for both, so that this open does not wait for a reader.
            let pipe = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(moved.join(LOCK))
                .unwrap();
            swept.join().unwrap();
            drop(pipe);
            assert!(waited, "the sweep did not wait at the named pipe");
        });

        assert!(mine.exists(), "a sweep removed a file behind the link");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: a lock that nobody holds is enough for a sweep. What the
    /// directory holds as its artifact, or that it holds none, changes nothing.
    #[test]
    fn a_sweep_removes_an_unlocked_directory_with_no_artifact_directory() {
        let temp = temp("bare-lock");
        let none = temp.join(format!("{SCRATCH_PREFIX}none"));
        let file = temp.join(format!("{SCRATCH_PREFIX}file"));
        for dir in [&none, &file] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(LOCK), b"").unwrap();
        }
        std::fs::write(file.join(ARTIFACT), b"").unwrap();

        sweep(&temp);

        assert!(!none.exists(), "a directory with no artifact was kept");
        assert!(!file.exists(), "a directory with a file was kept");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// A sweep that runs while other fetches start leaves each directory they
    /// make: no directory shows an unlocked `.lock` before its fetch holds it.
    #[test]
    fn a_sweep_never_takes_the_directory_of_a_fetch_that_is_starting() {
        let temp = temp("starting");
        let done = std::sync::atomic::AtomicBool::new(false);
        let lost = std::thread::scope(|scope| {
            for _ in 0..3 {
                scope.spawn(|| {
                    while !done.load(Ordering::Relaxed) {
                        sweep(&temp);
                    }
                });
            }
            let lost = (0..3000)
                .filter(|_| match scratch_in(&temp) {
                    Ok(fetched) => !fetched.path().is_dir(),
                    Err(_) => true,
                })
                .count();
            done.store(true, Ordering::Relaxed);
            lost
        });
        let _ = std::fs::remove_dir_all(&temp);
        assert_eq!(lost, 0, "a sweep removed the directory of a live fetch");
    }

    /// The drop of one fetch removes its directory while the sweeps of other
    /// fetches run, and it needs no second attempt for that.
    #[test]
    fn a_drop_removes_its_directory_while_other_fetches_sweep() {
        let temp = temp("dropping");
        let done = std::sync::atomic::AtomicBool::new(false);
        let kept = std::thread::scope(|scope| {
            for _ in 0..3 {
                scope.spawn(|| {
                    while !done.load(Ordering::Relaxed) {
                        sweep(&temp);
                    }
                });
            }
            let kept = (0..1000)
                .filter(|_| {
                    let mut fetched = scratch_in(&temp).unwrap();
                    let schema = fetched.path().join("schema");
                    std::fs::create_dir(&schema).unwrap();
                    std::fs::write(schema.join("kinds.yml"), b"kinds: []\n").unwrap();
                    let dir = fetched.dir.clone();
                    remove(&dir, fetched.lock.take(), 0);
                    dir.exists()
                })
                .count();
            done.store(true, Ordering::Relaxed);
            kept
        });
        let _ = std::fs::remove_dir_all(&temp);
        assert_eq!(kept, 0, "of 1000 drops, this many left their directory");
    }

    /// The lock of a fetch cannot be taken while its drop still removes the
    /// artifact, so no sweep removes the same directory.
    #[test]
    fn a_drop_keeps_its_lock_until_the_artifact_is_gone() {
        let temp = temp("locked");
        let mut fetched = scratch_in(&temp).unwrap();
        for at in 0..1000 {
            std::fs::write(fetched.path().join(format!("m{at}")), b"").unwrap();
        }
        let held = fetched.lock.take();
        let (dir, artifact) = (fetched.dir.clone(), fetched.artifact.clone());
        let done = std::sync::atomic::AtomicBool::new(false);
        let start = std::sync::Barrier::new(2);
        let taken = std::thread::scope(|scope| {
            let taken = scope.spawn(|| {
                let lock = std::fs::File::open(dir.join(LOCK)).unwrap();
                start.wait();
                while !done.load(Ordering::Relaxed) {
                    if lock.try_lock().is_ok() {
                        return artifact.exists();
                    }
                }
                false
            });
            start.wait();
            remove(&dir, held, 0);
            done.store(true, Ordering::Relaxed);
            taken.join().unwrap()
        });
        assert!(!taken, "the lock was free while the artifact was there");
        assert!(!dir.exists(), "the drop left the directory");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// A drop that cannot remove the artifact gives up after its bound with
    /// no panic, and leaves the lock file, so that the next sweep removes the
    /// directory. Windows refuses to remove the open file. Unix refuses to
    /// remove an entry of a directory that is not writable, except for root.
    #[test]
    fn a_drop_that_gives_up_leaves_a_directory_the_next_sweep_removes() {
        let temp = temp("refused");
        let fetched = scratch_in(&temp).unwrap();
        let dir = fetched.dir.clone();
        let schema = fetched.path().join("schema");
        std::fs::create_dir(&schema).unwrap();
        std::fs::write(schema.join("kinds.yml"), b"kinds: []\n").unwrap();
        // NTFS lists the lock file before the artifact, and tmpfs lists the
        // newest entry first. So name the lock again: a removal in the order
        // of the listing would take it first there too.
        std::fs::rename(dir.join(LOCK), dir.join(UNLOCKED)).unwrap();
        std::fs::rename(dir.join(UNLOCKED), dir.join(LOCK)).unwrap();

        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
        let held = options.open(schema.join("kinds.yml")).unwrap();
        #[cfg(unix)]
        let mode = |mode| {
            let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
            std::fs::set_permissions(&schema, mode).unwrap();
        };
        #[cfg(unix)]
        mode(0o555);

        let started = Instant::now();
        drop(fetched);
        let waited = started.elapsed();
        drop(held);

        if dir.exists() {
            assert!(waited >= Duration::from_secs(1), "{waited:?}");
            assert!(waited < Duration::from_secs(10), "{waited:?}");
            #[cfg(unix)]
            mode(0o755);
            sweep(&temp);
        }
        assert!(!dir.exists(), "the sweep left the directory of a drop");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #2824: a sweep that cannot remove the artifact can remove the lock file
    /// first. The next sweep still removes the directory. The setup is the one of
    /// `a_drop_that_gives_up_leaves_a_directory_the_next_sweep_removes`, and
    /// root removes the directory in the first sweep here too.
    #[test]
    fn a_sweep_that_stops_part_way_is_finished_by_the_next_sweep() {
        let temp = temp("stuck");
        let dir = temp.join(format!("{SCRATCH_PREFIX}stuck"));
        let schema = dir.join(ARTIFACT).join("schema");
        std::fs::create_dir_all(&schema).unwrap();
        std::fs::write(schema.join("kinds.yml"), b"kinds: []\n").unwrap();
        // Written last, and then named again, so that a removal in the order
        // of the listing takes the lock file first on NTFS and on tmpfs.
        std::fs::write(dir.join(UNLOCKED), b"").unwrap();
        std::fs::rename(dir.join(UNLOCKED), dir.join(LOCK)).unwrap();

        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
        let held = options.open(schema.join("kinds.yml")).unwrap();
        #[cfg(unix)]
        let mode = |mode| {
            let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
            std::fs::set_permissions(&schema, mode).unwrap();
        };
        #[cfg(unix)]
        mode(0o555);

        sweep(&temp);
        drop(held);

        if dir.exists() {
            #[cfg(unix)]
            mode(0o755);
            sweep(&temp);
        }
        assert!(!dir.exists(), "the next sweep left the directory");
        let _ = std::fs::remove_dir_all(&temp);
    }

    /// #1971: the directory a fetch hands back holds the lock, so a sweep in
    /// another fetch leaves it, and the artifact directory holds no lock file.
    #[test]
    fn a_live_fetch_holds_its_lock_and_its_artifact_holds_no_lock_file() {
        let fetched = scratch().unwrap();
        let held = fetched.dir.join(LOCK);
        let other = std::fs::File::open(&held).unwrap();
        assert!(
            other.try_lock().is_err(),
            "the lock of a live fetch could be taken"
        );
        drop(other);
        assert!(!fetched.path().join(LOCK).exists());
        let dir = fetched.dir.clone();
        drop(fetched);
        assert!(!dir.exists(), "the drop left the directory");
    }

    /// A listener on 127.0.0.1. `/a` waits `SLOW_HOP` and then redirects to
    /// `/b`. `/c` sends its headers and never its body. Every other request
    /// is held open without a byte. The count is of requests received.
    fn slow_redirect_then_silence() -> (String, std::sync::Arc<AtomicU64>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let count = std::sync::Arc::new(AtomicU64::new(0));
        let seen = std::sync::Arc::clone(&count);
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut request = [0_u8; 4096];
                let read = stream.read(&mut request).unwrap_or(0);
                if read == 0 {
                    continue;
                }
                seen.fetch_add(1, Ordering::SeqCst);
                let line = String::from_utf8_lossy(&request[..read]).to_string();
                match line.split_whitespace().nth(1) {
                    Some("/a") => {
                        std::thread::sleep(SLOW_HOP);
                        let _ = stream.write_all(
                            b"HTTP/1.1 302 Found\r\nLocation: /b\r\nContent-Length: 0\r\n\r\n",
                        );
                    }
                    Some("/c") => {
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n");
                    }
                    _ => {}
                }
                held.push(stream);
            }
        });
        (base, count)
    }

    /// The refusal of `fetch_within(location, connect, total)`, run on a
    /// thread that the case abandons after ten seconds, so that a fetch with
    /// no bound fails the case rather than hangs the suite.
    fn refused_within(location: String, connect: Duration, total: Duration) -> Error {
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(fetch_within(&location, None, connect, total).map(|_| ()));
        });
        match receive.recv_timeout(Duration::from_secs(10)) {
            Ok(result) => result.expect_err("the fetch did not refuse"),
            Err(_) => panic!("the fetch was still running after 10 s"),
        }
    }

    /// How long `/a` of [`slow_redirect_then_silence`] waits before it
    /// answers: most of a one-second bound, so that a bound reset at each hop
    /// would run well past one bound in all.
    const SLOW_HOP: Duration = Duration::from_millis(700);

    /// #1971: the bound is on the whole fetch and not on one hop. The first
    /// hop spends 0.7 s of a 1 s bound, and the silent second hop gets the
    /// 0.3 s left, so the fetch ends near 1 s. A bound reset at each hop ends
    /// near 1.7 s. The sentence names the location and the bound.
    #[test]
    fn the_bound_holds_across_a_redirect_to_a_server_that_never_answers() {
        let (base, _count) = slow_redirect_then_silence();
        let started = Instant::now();
        let refused = refused_within(
            format!("{base}/a"),
            Duration::from_secs(1),
            Duration::from_secs(1),
        );
        let elapsed = started.elapsed();
        assert!(
            elapsed >= Duration::from_millis(900) && elapsed < Duration::from_millis(1400),
            "the fetch took {elapsed:?} against a bound of 1 s over the whole fetch"
        );
        let text = refused.to_string();
        assert!(matches!(refused, Error::Transport(_)), "{text}");
        assert!(
            text.contains(&format!("{base}/b")) && text.contains("timed out after 1 s"),
            "{text}"
        );
    }

    /// #1971: a body that never arrives is held by the same bound, and names
    /// it, rather than failing as an ordinary read error.
    #[test]
    fn a_body_that_never_arrives_is_held_by_the_bound() {
        let (base, _count) = slow_redirect_then_silence();
        let started = Instant::now();
        let refused = refused_within(
            format!("{base}/c"),
            Duration::from_secs(1),
            Duration::from_secs(1),
        );
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_secs(3), "took {elapsed:?}");
        let text = refused.to_string();
        assert!(
            text.contains(&format!("{base}/c")) && text.contains("timed out after 1 s"),
            "{text}"
        );
    }

    /// #1971: a fetch whose bound is spent before a hop sends no request.
    #[test]
    fn a_spent_bound_refuses_before_the_next_request() {
        let (base, count) = slow_redirect_then_silence();
        let refused = refused_within(format!("{base}/a"), Duration::from_secs(1), Duration::ZERO);
        assert!(refused.to_string().contains("timed out"), "{refused}");
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            count.load(Ordering::SeqCst),
            0,
            "a request went out on a spent bound"
        );
    }

    /// #1971: both clients bound a connection. A loopback listener accepts a
    /// connection at once, so no case here can make one wait, and this case
    /// reads the bound off each client instead.
    #[test]
    fn both_clients_bound_a_connection_and_follow_no_redirect() {
        let (proxied, direct) = agents(CONNECT_TIMEOUT);
        for agent in [&proxied, &direct] {
            assert_eq!(agent.config().timeouts().connect, Some(CONNECT_TIMEOUT));
            assert_eq!(agent.config().max_redirects(), 0);
        }
        assert!(direct.config().proxy().is_none());
    }

    /// #1971: a connection that does not open names the connect bound, not
    /// the total one. The case reads the sentence alone, because a loopback
    /// address refuses a connection at once rather than letting it wait, and
    /// this suite reaches no other host.
    #[test]
    fn a_connect_timeout_names_the_connect_bound() {
        let refused = transport(
            "https://192.0.2.1/x.zip",
            &ureq::Error::Timeout(ureq::Timeout::Connect),
            Duration::from_secs(10),
            Duration::from_secs(30),
        );
        assert_eq!(
            refused.to_string(),
            "fetching https://192.0.2.1/x.zip timed out: the connection did not open within 10 s"
        );
    }

    /// A server on 127.0.0.1 that answers `/body` with `body`, `/moved` with
    /// a 302 to `/body`, and `/away` with a 302 to plain http on another
    /// host.
    fn serve_body(body: Vec<u8>) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port binds");
        let base = format!("http://{}", listener.local_addr().expect("the port reads"));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut request = [0_u8; 4096];
                let read = stream.read(&mut request).unwrap_or(0);
                let line = String::from_utf8_lossy(&request[..read]).to_string();
                let head = match line.split_whitespace().nth(1).unwrap_or("") {
                    "/body" => format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    "/moved" => "HTTP/1.1 302 Found\r\nLocation: /body\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    "/away" => "HTTP/1.1 302 Found\r\nLocation: http://example.invalid/body\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                };
                let _ = stream.write_all(head.as_bytes());
                if head.starts_with("HTTP/1.1 200") {
                    let _ = stream.write_all(&body);
                }
            }
        });
        base
    }

    /// #1607: the body fetch returns the bytes the server sent, behind a
    /// redirect too, and it is not a zip.
    #[test]
    fn a_body_fetch_returns_the_bytes_and_follows_a_redirect() {
        let base = serve_body(b"{\"format\": 1}".to_vec());
        for path in ["/body", "/moved"] {
            let body = fetch_bytes(&format!("{base}{path}")).expect("the body is read");
            assert_eq!(body, b"{\"format\": 1}");
        }
    }

    /// The bound of a body fetch is on the bytes. `ureq` refuses a body that
    /// reaches its limit, so a body one byte under the limit is read, and a
    /// body of the limit is refused with the location named.
    #[test]
    fn a_body_of_the_bound_is_read_and_one_byte_past_it_is_refused() {
        let base = serve_body(vec![0_u8; 64]);
        let location = format!("{base}/body");
        let (connect, total) = (CONNECT_TIMEOUT, TOTAL_TIMEOUT);
        let read = body_within(&location, None, connect, total, 65).expect("the bound admits it");
        assert_eq!(read.len(), 64);
        let refused = body_within(&location, None, connect, total, 64).expect_err("past the bound");
        assert!(matches!(refused, Error::Transport(_)), "{refused:?}");
        assert!(
            refused
                .to_string()
                .contains(&format!("reading {location} failed")),
            "{refused}"
        );
    }

    /// The gate of a body fetch is the gate of [`fetch`]: a location that is
    /// not https and not this machine is refused before a request, a redirect
    /// off this machine over plain http is refused, and an error status names
    /// the location.
    #[test]
    fn a_body_fetch_goes_through_the_same_gate_as_the_zip_fetch() {
        let refused =
            fetch_bytes("http://example.invalid/releases.json").expect_err("not loopback");
        assert!(matches!(refused, Error::Scheme(_)), "{refused:?}");
        let refused = fetch_bytes("ftp://127.0.0.1/releases.json").expect_err("not http");
        assert!(matches!(refused, Error::Scheme(_)), "{refused:?}");

        let base = serve_body(Vec::new());
        let refused = fetch_bytes(&format!("{base}/away")).expect_err("a redirect off the host");
        assert!(matches!(refused, Error::Scheme(_)), "{refused:?}");
        assert!(refused.to_string().contains("redirected to"), "{refused}");
        let refused = fetch_bytes(&format!("{base}/absent")).expect_err("a 404");
        assert!(matches!(refused, Error::Transport(_)), "{refused:?}");
        assert!(refused.to_string().contains("404"), "{refused}");
    }

    /// The shipped bound of a body fetch, on the wire: a body of exactly
    /// [`TEXT_LIMIT`] bytes is read whole, and one byte more is refused.
    #[test]
    fn the_body_fetch_reads_four_mebibytes_and_not_one_byte_more() {
        assert_eq!(TEXT_LIMIT, 4 * 1024 * 1024);
        let size = usize::try_from(TEXT_LIMIT).expect("the bound fits");
        let base = serve_body(vec![0_u8; size]);
        let read = fetch_bytes(&format!("{base}/body")).expect("the bound admits it");
        assert_eq!(read.len(), size);
        let base = serve_body(vec![0_u8; size + 1]);
        let refused = fetch_bytes(&format!("{base}/body")).expect_err("past the bound");
        assert!(matches!(refused, Error::Transport(_)), "{refused:?}");
    }
}
