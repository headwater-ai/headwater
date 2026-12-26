// SPDX-License-Identifier: Apache-2.0
//! #1971: `headwater taxonomy vendor <location>` against a server that holds
//! the connection and never answers, and against a vendor that dies while it
//! unpacks.
//!
//! The first case holds the bound on the whole fetch: before #1971 the client
//! set no timeout, and a vendor against a silent server waited forever. The
//! second holds the sweep: a vendor killed while it unpacks leaves its
//! temporary directory behind, and the next vendor removes it.
//!
//! #2577: the credential that the environment gives `vendor`. A server here
//! records the bytes of each request, so a case reads what was on the wire and
//! not what the client says it sent. Every value is made up.
//! Every server here listens on 127.0.0.1, and the suite reaches no other host.
#![cfg(feature = "fetch")]

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The bound on the whole fetch that `headwater-fetch` states as
/// `TOTAL_TIMEOUT`. A test crate cannot read a private constant, so the
/// number is written twice, and this case fails if the two disagree upward.
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30);

const AUTHORIZATION: &str = "HEADWATER_VENDOR_AUTHORIZATION";
const ORIGIN: &str = "HEADWATER_VENDOR_ORIGIN";

const ANY_DIGEST: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(std::path::PathBuf);

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new, empty directory under the system temporary directory, keyed on the
/// process, the case and a counter, because cargo runs the cases as threads
/// of one process.
fn scratch(label: &str) -> Scratch {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let dir = Scratch(std::env::temp_dir().join(format!(
        "hw-vendor-fetch-{label}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch directory is made");
    dir
}

/// A listener on 127.0.0.1 that accepts every connection and never writes a
/// byte. The streams stay open in the thread, so the client sees a server
/// that is there and silent rather than one that hangs up.
fn serve_silence() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for stream in listener.incoming().flatten() {
            held.push(stream);
        }
    });
    base
}

/// A listener on 127.0.0.1 that answers `/x.zip` with `body` and every other
/// path with a 404.
#[cfg(unix)]
fn serve(body: Vec<u8>) -> String {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
            let (head, payload): (String, &[u8]) = if path == "/x.zip" {
                (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    &body,
                )
            } else {
                (
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string(),
                    &[],
                )
            };
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(payload);
        }
    });
    base
}

/// `variables` stand in for what CI holds, and no other test gives one.
fn vendor(
    root: &Path,
    location: &str,
    tmpdir: Option<&Path>,
    variables: &[(&str, &std::ffi::OsStr)],
) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command
        .current_dir(root)
        .args(["taxonomy", "vendor", location, "--expect", ANY_DIGEST])
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove(AUTHORIZATION)
        .env_remove(ORIGIN)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(tmpdir) = tmpdir {
        command.env("TMPDIR", tmpdir);
    }
    for (name, value) in variables {
        command.env(name, value);
    }
    command.spawn().expect("the binary starts")
}

/// Wait for `child` until `limit`, and kill it there, so that a case on a
/// client with no bound fails rather than hangs the suite.
fn wait_within(mut child: Child, limit: Duration) -> (Option<i32>, String, Duration) {
    use std::io::Read;
    let started = Instant::now();
    loop {
        if child.try_wait().expect("the child is polled").is_some() {
            break;
        }
        if started.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "the vendor was still running after {} s and was killed",
                limit.as_secs()
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let elapsed = started.elapsed();
    let status = child.wait().expect("the child is reaped");
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    (status.code(), stderr, elapsed)
}

#[test]
fn a_vendor_from_a_server_that_never_answers_exits_1_within_the_bound_and_names_the_host() {
    let root = scratch("silent");
    let base = serve_silence();
    let location = format!("{base}/x.zip");
    let child = vendor(&root, &location, None, &bound(&base));
    let (code, stderr, elapsed) = wait_within(child, TOTAL_TIMEOUT + Duration::from_secs(10));
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        elapsed < TOTAL_TIMEOUT + Duration::from_secs(5),
        "the vendor took {elapsed:?}, past the bound of {TOTAL_TIMEOUT:?}"
    );
    assert!(
        stderr.contains("127.0.0.1") && stderr.contains("timed out"),
        "the refusal does not name the host and the timeout:\n{stderr}"
    );
    assert!(!stderr.contains(HALF), "{stderr}");
    let _ = std::fs::remove_dir_all(&root);
}

/// The `headwater-fetch-*` entries of `dir`.
#[cfg(unix)]
fn fetch_dirs(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("headwater-fetch-"))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A zip with one member of `size` zero bytes, which deflates to a small body
/// and takes long enough to unpack that a kill can land inside it.
#[cfg(unix)]
fn zeros_zip(size: usize) -> Vec<u8> {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    writer
        .start_file(
            "zeros.bin",
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .large_file(false),
        )
        .expect("the member starts");
    let block = vec![0_u8; 1024 * 1024];
    let mut left = size;
    while left > 0 {
        let take = left.min(block.len());
        writer.write_all(&block[..take]).expect("the member writes");
        left -= take;
    }
    writer.finish().expect("the archive closes").into_inner()
}

/// Start a vendor of `location` under `tmpdir` and kill it the moment its
/// temporary directory appears. The directory it left, or `None` when the
/// vendor finished before the kill landed.
#[cfg(unix)]
fn kill_mid_unpack(root: &Path, location: &str, tmpdir: &Path) -> Option<PathBuf> {
    let mut child = vendor(root, location, Some(tmpdir), &[]);
    let started = Instant::now();
    loop {
        // Kill once the member file exists, so that the kill lands inside
        // the unpack and not in the moment between making the directory and
        // locking it, which a sweep cannot tell from a live fetch.
        let writing = fetch_dirs(tmpdir).into_iter().find(|dir| {
            dir.join("zeros.bin").exists() || dir.join("artifact").join("zeros.bin").exists()
        });
        if let Some(left) = writing {
            let _ = child.kill();
            // A signal leaves no exit code. A code means the vendor finished
            // before the kill landed, and its own drop removed the directory.
            let killed = child.wait().expect("the child is reaped").code().is_none();
            return (killed && left.exists()).then_some(left);
        }
        if child.try_wait().expect("the child is polled").is_some() {
            return None;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the vendor made no temporary directory in 60 s"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(unix)]
#[test]
fn a_vendor_killed_mid_unpack_leaves_nothing_once_the_next_vendor_starts() {
    let root = scratch("killed-root");
    let tmpdir = scratch("killed-tmp");
    let base = serve(zeros_zip(60 * 1024 * 1024));
    let location = format!("{base}/x.zip");

    let mut left = None;
    for _ in 0..3 {
        left = kill_mid_unpack(&root, &location, &tmpdir);
        if left.is_some() {
            break;
        }
    }
    let left = left.expect("no kill landed inside the unpack in three tries");
    assert!(
        left.exists(),
        "the killed vendor left no directory to sweep"
    );

    // A directory that a live vendor holds: its lock is taken by this process.
    let live = tmpdir.join("headwater-fetch-live-0-0");
    std::fs::create_dir_all(&live).expect("the live directory is made");
    let lock = std::fs::File::create(live.join(".lock")).expect("the lock file is made");
    lock.lock().expect("the lock is taken");

    let child = vendor(&root, &format!("{base}/missing.zip"), Some(&tmpdir), &[]);
    let (code, stderr, _elapsed) = wait_within(child, TOTAL_TIMEOUT + Duration::from_secs(10));
    assert_eq!(code, Some(1), "a 404 was accepted:\n{stderr}");
    assert!(
        !left.exists(),
        "the next vendor left the killed vendor's directory {} in place",
        left.display()
    );
    assert!(
        live.exists(),
        "the next vendor removed a directory a live vendor holds"
    );

    drop(lock);
    let _ = std::fs::remove_dir_all(&tmpdir);
    let _ = std::fs::remove_dir_all(&root);
}

/// The credential of every case below, and the half of it that a log would
/// give away without its scheme word.
const VALUE: &str = "Basic aHc6TUFERS1VUC1WQUxVRQ==";
const HALF: &str = "aHc6TUFERS1VUC1WQUxVRQ";

/// The requests a server read, each as the bytes of its head.
type Requests = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

/// A server on 127.0.0.1 that records the head of each request and answers
/// with what `answer` gives for its path.
fn recording(answer: impl Fn(&str) -> String + Send + 'static) -> (String, Requests) {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    let requests = Requests::default();
    let seen = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = Vec::new();
            let mut byte = [0_u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                match stream.read(&mut byte) {
                    Ok(1) => head.push(byte[0]),
                    _ => break,
                }
            }
            let head = String::from_utf8_lossy(&head).into_owned();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
            seen.lock().expect("the record is whole").push(head);
            let _ = stream.write_all(answer(&path).as_bytes());
        }
    });
    (base, requests)
}

/// An answer with `status`, the extra header lines `headers` and `body`.
fn answer(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// The values of the `Authorization` headers of one recorded request.
fn authorizations(request: &str) -> Vec<String> {
    request
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("authorization"))
        .map(|(_, value)| value.trim().to_string())
        .collect()
}

/// Run `headwater taxonomy vendor` at `root` with `arguments` and the given
/// variables. The exit code, standard output and standard error.
fn vendor_with(
    root: &Path,
    arguments: &[&str],
    variables: &[(&str, &std::ffi::OsStr)],
) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command
        .current_dir(root)
        .args(["taxonomy", "vendor"])
        .args(arguments)
        .env_remove(AUTHORIZATION)
        .env_remove(ORIGIN)
        .env("RUST_BACKTRACE", "1")
        .env("RUST_LOG", "trace")
        .stdin(Stdio::null());
    for (name, value) in variables {
        command.env(name, value);
    }
    let output = command.output().expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The two variables: the made-up credential, bound to `origin`.
fn bound(origin: &str) -> [(&'static str, &std::ffi::OsStr); 2] {
    [(AUTHORIZATION, VALUE.as_ref()), (ORIGIN, origin.as_ref())]
}

/// A declaration at `root` that states `location` and a digest.
fn declare(root: &Path, location: &str, digest: &str) {
    std::fs::create_dir_all(root.join(".headwater")).expect("the directory is made");
    std::fs::write(
        root.join(".headwater/taxonomy.yml"),
        format!(
            "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\n  digest: {digest}\n  location: {location}\ncorpus:\n  root: docs\n"
        ),
    )
    .expect("the declaration is written");
}

/// A pull request can edit the declaration while CI holds the credential. So
/// the location it names decides nothing about who receives the value: the
/// origin comes from the environment, and a server at another one, another
/// port included, gets a request with no credential. The digest is edited
/// too, because the same pull request can edit it.
///
/// The first half is the control: the bound server does receive the value,
/// once, so a client that never sends it fails here.
#[test]
fn a_location_edited_to_another_origin_receives_no_credential() {
    let root = scratch("edited");
    let (ours, at_ours) = recording(|_| answer("404 Not Found", "", ""));
    let (theirs, at_theirs) = recording(|_| answer("404 Not Found", "", ""));

    declare(&root, &format!("{ours}/x.zip"), ANY_DIGEST);
    let (code, stdout, stderr) = vendor_with(&root, &[], &bound(&ours));
    assert_eq!(code, Some(1), "{stderr}");
    assert!(!stderr.contains("was not sent"), "{stderr}");
    assert!(!format!("{stdout}{stderr}").contains(HALF), "{stderr}");
    let requests = at_ours.lock().expect("the record is whole").clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(authorizations(&requests[0]), [VALUE]);

    for digest in [ANY_DIGEST.to_string(), ANY_DIGEST.replace('0', "1")] {
        declare(&root, &format!("{theirs}/x.zip"), &digest);
        let (code, stdout, stderr) = vendor_with(&root, &[], &bound(&ours));
        assert_eq!(code, Some(1), "{stderr}");
        assert!(
            stderr.contains("was not sent") && stderr.contains(&ours) && stderr.contains(&theirs),
            "no line names both origins:\n{stderr}"
        );
        assert!(!format!("{stdout}{stderr}").contains(HALF), "{stderr}");
    }
    let requests = at_theirs.lock().expect("the record is whole").clone();
    assert_eq!(requests.len(), 2, "the fetch goes on without the value");
    for request in &requests {
        assert_eq!(authorizations(request), Vec::<String>::new(), "{request}");
        assert!(!request.contains(HALF), "{request}");
    }
    assert_eq!(at_ours.lock().expect("the record is whole").len(), 1);
}

/// A pair of variables that `vendor` cannot use stops it before it opens a
/// connection. The message names the variable and repeats neither value.
#[test]
fn variables_that_vendor_cannot_use_are_refused_before_any_connection() {
    let root = scratch("unusable");
    let (base, requests) = recording(|_| answer("404 Not Found", "", ""));
    let location = format!("{base}/x.zip");
    let arguments = [location.as_str(), "--expect", ANY_DIGEST];
    let refused = |variables: &[(&str, &std::ffi::OsStr)], names: &[&str]| {
        let (code, stdout, stderr) = vendor_with(&root, &arguments, variables);
        assert_eq!(code, Some(1), "{variables:?}: {stderr}");
        for name in names {
            assert!(stderr.contains(name), "{variables:?}: no {name}: {stderr}");
        }
        for part in [HALF, "evil", "MADE-UP"] {
            assert!(
                !format!("{stdout}{stderr}").contains(part),
                "{variables:?} printed {part}: {stderr}"
            );
        }
    };

    refused(&[(AUTHORIZATION, VALUE.as_ref())], &[AUTHORIZATION, ORIGIN]);
    refused(&bound(""), &[AUTHORIZATION, ORIGIN]);

    for value in [
        format!("{VALUE}\n"),
        format!("{VALUE}\r\nHost: evil"),
        format!("{VALUE}\nX-Evil: evil"),
        format!("\n{VALUE}"),
        format!("{VALUE}\t"),
        format!("{VALUE}\u{7f}"),
        format!("{VALUE}\u{e9}"),
    ] {
        refused(
            &[(AUTHORIZATION, value.as_ref()), (ORIGIN, base.as_ref())],
            &[AUTHORIZATION],
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let raw = std::ffi::OsStr::from_bytes(b"Basic \xff\xfeMADE-UP");
        refused(
            &[(AUTHORIZATION, raw), (ORIGIN, base.as_ref())],
            &[AUTHORIZATION],
        );
        refused(&[(AUTHORIZATION, VALUE.as_ref()), (ORIGIN, raw)], &[ORIGIN]);
    }

    for origin in [
        format!("{base}/"),
        format!("{base}/x.zip"),
        format!("{base}?a=b"),
        format!("{base}#a"),
        base.replace("http://", "http://u:MADE-UP@"),
        base.replace("http://", "ftp://"),
        base.replace("http://", ""),
        "http://artifacts.example.invalid".to_string(),
        VALUE.to_string(),
    ] {
        refused(&bound(&origin), &[ORIGIN]);
    }
    assert_eq!(
        requests.lock().expect("the record is whole").len(),
        0,
        "a refusal opened a connection"
    );

    // An empty credential is no credential, as an unset secret is in CI.
    let (_code, _stdout, stderr) = vendor_with(
        &root,
        &arguments,
        &[(AUTHORIZATION, "".as_ref()), (ORIGIN, base.as_ref())],
    );
    let requests = requests.lock().expect("the record is whole").clone();
    assert_eq!(requests.len(), 1, "{stderr}");
    assert_eq!(authorizations(&requests[0]), Vec::<String>::new());
}

/// Each way a fetch ends, with the credential on its first request, prints
/// neither the value nor its base64 half. A 401 and a 403 name the status,
/// the address and the two variables, and do not judge the value.
#[test]
fn no_output_holds_the_credential_on_any_failure() {
    let root = scratch("leaks");
    let (base, requests) = recording(|path| match path.split('?').next().unwrap_or(path) {
        "/401.zip" => answer("401 Unauthorized", "", "no"),
        "/403.zip" => answer("403 Forbidden", "", "no"),
        "/500.zip" => answer("500 Internal Server Error", "", "no"),
        "/text.zip" => answer("200 OK", "", "not an archive"),
        "/loop.zip" => answer("302 Found", "Location: /loop.zip\r\n", ""),
        "/nowhere.zip" => answer("302 Found", "", ""),
        "/off.zip" => answer(
            "302 Found",
            "Location: http://u:MADE-UP@example.invalid/x.zip?signature=MADE-UP#MADE-UP\r\n",
            "",
        ),
        "/broken.zip" => "nonsense\r\n\r\n".to_string(),
        _ => String::new(),
    });
    for name in [
        "401", "403", "500", "text", "loop", "nowhere", "off", "broken", "hangup",
    ] {
        let location = format!("{base}/{name}.zip");
        let signed = format!("{location}?signature=MADE-UP");
        requests.lock().expect("the record is whole").clear();
        let (code, stdout, stderr) =
            vendor_with(&root, &[&signed, "--expect", ANY_DIGEST], &bound(&base));
        assert_eq!(code, Some(1), "{name}: {stderr}");
        let first = requests.lock().expect("the record is whole")[0].clone();
        assert_eq!(authorizations(&first), [VALUE], "{name}");
        assert!(stderr.contains(&location), "{name}: {stderr}");
        for part in [HALF, "MADE-UP"] {
            assert!(
                !format!("{stdout}{stderr}").contains(part),
                "{name} printed {part}:\n{stdout}{stderr}"
            );
        }
        if name == "401" || name == "403" {
            for named in [name, AUTHORIZATION, ORIGIN] {
                assert!(stderr.contains(named), "{name}: no {named}: {stderr}");
            }
        }
    }

    // A port that nothing listens on.
    let free = TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let closed = format!("http://{}", free.local_addr().expect("the port reads"));
    drop(free);
    let (code, stdout, stderr) = vendor_with(
        &root,
        &[&format!("{closed}/x.zip"), "--expect", ANY_DIGEST],
        &bound(&closed),
    );
    assert_eq!(code, Some(1), "{stderr}");
    assert!(!format!("{stdout}{stderr}").contains(HALF), "{stderr}");
}

/// A password in the address is on neither stream, in the forms where a `/`,
/// a `?` or a `#` in it ends the host early included. At the bound origin the
/// variable takes the place of the user information, and one header is sent.
#[test]
fn a_password_in_the_location_is_never_printed_and_the_variable_replaces_it() {
    let root = scratch("userinfo");
    let (base, requests) = recording(|_| answer("401 Unauthorized", "", ""));
    let authority = base.trim_start_matches("http://");
    let https = authority.replace("127.0.0.1", "u:SECRET/PW@127.0.0.1");
    for location in [
        format!("http://u:SECRETPW@{authority}/x.zip"),
        format!("http://{authority}/x.zip?signature=SECRETPW"),
        format!("http://{authority}/x.zip?signature=SECRET@PW"),
        format!("https://{https}/x.zip"),
        "https://u:SECRET/PW@127.0.0.1:9/x".to_string(),
        "https://u:SECRET#PW@127.0.0.1:9/x".to_string(),
        "https://u:SECRET?PW@127.0.0.1:9/x".to_string(),
        "http://127.0.0.1:9/SECRET@PW:x@127.0.0.1/".to_string(),
        "http://u:SECRET/PW@127.0.0.1:9/x".to_string(),
        "http://127.0.0.1:SECRET\\@127.0.0.1:9/x".to_string(),
    ] {
        for variables in [&bound(&base)[..], &[]] {
            let (code, stdout, stderr) =
                vendor_with(&root, &[&location, "--expect", ANY_DIGEST], variables);
            assert_eq!(code, Some(1), "{location}: {stderr}");
            assert!(
                !format!("{stdout}{stderr}").contains("SECRET")
                    && !stderr.contains("dTpTRUNSRVRQVw"),
                "{location}: {stderr}"
            );
        }
    }

    requests.lock().expect("the record is whole").clear();
    let location = format!("http://u:SECRETPW@{authority}/x.zip");
    vendor_with(&root, &[&location, "--expect", ANY_DIGEST], &bound(&base));
    let requests = requests.lock().expect("the record is whole").clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(authorizations(&requests[0]), [VALUE]);
}

/// Run `taxonomy vendor <argument> --expect <ANY_DIGEST>` in `root`, and
/// return the exit code and each of the two streams.
fn vendor_streams(root: &Path, argument: &str) -> (Option<i32>, String, String) {
    let output = vendor(root, argument, None, &[])
        .wait_with_output()
        .expect("the vendor ends");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// #2701: an argument with a scheme that is not `http` or `https` is an
/// address, and an address can be signed. Before this, `vendor` read it as a
/// path and printed it whole, twice: once as the path, with one slash, and
/// once as it was typed. So each row is read for the parts of the argument,
/// and not for the argument.
#[test]
fn an_argument_with_another_scheme_is_refused_and_no_part_of_it_is_printed() {
    for (argument, scheme, absent) in [
        ("ftp://h/a?sig=SEC", Some("ftp"), &["SEC", "sig", "?"][..]),
        (
            "ftp://u:PW@h/a#FRAG",
            Some("ftp"),
            &["PW", "FRAG", "@", "#"],
        ),
        (
            "s3://b/k?X-Amz-Signature=SEC",
            Some("s3"),
            &["SEC", "X-Amz", "?"],
        ),
        ("file:///tmp/x?sig=SEC", Some("file"), &["SEC", "sig", "?"]),
        ("git+ssh-2.0://u:PW@h/a", Some("git+ssh-2.0"), &["PW", "@"]),
        // One digit is not a drive letter, so it is a scheme.
        ("1://h/a?sig=SEC", Some("1"), &["SEC", "sig", "?"]),
        // A letter outside ASCII is in no scheme, so it is not printed.
        ("ft\u{e9}://h/a?sig=SEC", None, &["SEC", "\u{e9}", "?"]),
        ("f_p://h/a?sig=SEC", None, &["SEC", "f_p", "?"]),
        // No scheme that RFC 3986 allows, so the scheme is not printed
        // either: a mark in it would reorder the line.
        (
            "ht\u{200f}tp://h/x?sig=SEC",
            None,
            &["SEC", "\u{200f}", "?"],
        ),
        ("f?SEC://h/a", None, &["SEC", "?"]),
        ("FTP://h/a?sig=SEC", Some("FTP"), &["SEC", "sig", "?"]),
        // A space before `https` makes another scheme, and not a location
        // that the fetch takes or a path.
        (" https://h/a?sig=SEC", None, &["SEC", "sig", "?"]),
    ] {
        let root = scratch("another-scheme");
        let (code, stdout, stderr) = vendor_streams(&root, argument);
        assert_eq!(code, Some(1), "{argument:?}:\n{stderr}");
        for part in absent.iter().chain(&["h/a", "tmp/x", "b/k", "h/x"]) {
            assert!(
                !stdout.contains(part) && !stderr.contains(part),
                "{argument:?} printed {part:?}:\n{stdout}\n{stderr}"
            );
        }
        assert!(
            stderr.contains("takes a directory or an `https://` location"),
            "the refusal does not say what `vendor` takes:\n{stderr}"
        );
        match scheme {
            Some(scheme) => assert!(
                stderr.contains(&format!("the scheme `{scheme}`")),
                "the refusal does not name the scheme of {argument:?}:\n{stderr}"
            ),
            None => assert!(
                stderr.contains("another scheme") && !stderr.contains("the scheme `"),
                "the refusal prints a scheme that is not one:\n{stderr}"
            ),
        }
        assert!(
            !stderr.contains("release.yml"),
            "{argument:?} was read as a path:\n{stderr}"
        );
        assert!(!root.join(".headwater/packages").exists());
    }
}

/// The refusal comes before any path is read: a directory at the path that
/// the argument spells, with a `release.yml` in it, is not opened.
#[cfg(unix)]
#[test]
fn an_argument_with_another_scheme_is_refused_where_a_directory_has_its_name() {
    let root = scratch("another-scheme-dir");
    let dir = root.join("ftp:/h/a");
    std::fs::create_dir_all(&dir).expect("the directory is made");
    std::fs::write(dir.join("release.yml"), "package: acme/x\n").expect("the file writes");
    let (code, stdout, stderr) = vendor_streams(&root, "ftp://h/a");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("the scheme `ftp`") && !stderr.contains("h/a"),
        "the argument was read as a path:\n{stdout}\n{stderr}"
    );
    // The same directory by a path that has no scheme is read, so the refusal
    // above is the rule and not a directory that cannot be read.
    let (code, _, stderr) = vendor_streams(&root, "./ftp://h/a");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        !stderr.contains("scheme") && stderr.contains("ftp:"),
        "a path that opens `./` was not read as a path:\n{stderr}"
    );
}

/// What the rule leaves a path: text with a `/` or a `\` before the `://`,
/// one letter before it (a Windows drive), and nothing before it.
#[test]
fn an_argument_that_spells_a_path_is_still_read_as_a_path() {
    for argument in [
        "./ftp://h/a",
        "dir/ftp://h/a",
        "dir\\ftp://h/a",
        "C://dir",
        "://dir",
        "ftp:/h/a",
        "ftp-dir",
    ] {
        let root = scratch("path-spelling");
        let (code, _, stderr) = vendor_streams(&root, argument);
        assert_eq!(code, Some(1), "{argument:?}:\n{stderr}");
        assert!(
            !stderr.contains("scheme") && stderr.contains("release.yml"),
            "{argument:?} was not read as a path:\n{stderr}"
        );
    }
}

/// The rule leaves `https` and `http` to the fetch, in any case of the
/// letters: the argument is fetched, and the message that says so holds no
/// query. Nothing listens on port 1, so the fetch fails at once.
#[test]
fn an_https_argument_is_still_fetched_and_not_refused_for_its_scheme() {
    for (argument, shown) in [
        ("https://127.0.0.1:1/a?sig=SEC", "https://127.0.0.1:1/a"),
        ("HTTPS://127.0.0.1:1/a?sig=SEC", "HTTPS://127.0.0.1:1/a"),
        ("HTTP://127.0.0.1:1/a?sig=SEC", "HTTP://127.0.0.1:1/a"),
    ] {
        let root = scratch("https-kept");
        let (code, stdout, stderr) = vendor_streams(&root, argument);
        assert_eq!(code, Some(1), "{argument:?}:\n{stderr}");
        assert!(
            !stderr.contains("scheme") && stderr.contains(&format!("fetching {shown} failed")),
            "{argument:?} was not fetched:\n{stderr}"
        );
        assert!(
            !stdout.contains("SEC") && !stderr.contains("SEC"),
            "{argument:?} printed its query:\n{stdout}\n{stderr}"
        );
    }
}
