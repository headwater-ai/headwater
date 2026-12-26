// SPDX-License-Identifier: Apache-2.0
//! The fetch against a server on `127.0.0.1`, so the suite reaches no other
//! host and runs offline.

use std::io::{Read, Write};
use std::net::TcpListener;

/// A zip with one file at the root and one in a directory.
fn archive() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file("headwater-package.yml", options).unwrap();
    writer.write_all(b"name: acme/example\n").unwrap();
    writer.start_file("schema/kinds.yml", options).unwrap();
    writer.write_all(b"kinds: []\n").unwrap();
    writer.finish().unwrap().into_inner()
}

/// A zip whose one member is a mebibyte of zeros more than the 64 MiB a
/// fetch writes. It deflates to about 64 KiB, well under the 64 MiB a fetch
/// reads, so only the bound on what is unpacked can refuse it.
fn bomb() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    writer.start_file("zeros.bin", options).unwrap();
    let chunk = vec![0_u8; 1024 * 1024];
    for _ in 0..65 {
        writer.write_all(&chunk).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// A zip of 4,097 empty members, one more than a fetch unpacks. It is a few
/// hundred kilobytes and unpacks to no bytes at all, so only the count of
/// members can refuse it.
fn many() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for at in 0..4097 {
        writer.start_file(format!("m{at}.bin"), options).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// Serve `count` requests. `/moved` answers 302 to `/x.zip`, `/x.zip` answers
/// with the archive, `/bomb.zip` with [`bomb`], `/many.zip` with [`many`], and
/// anything else answers 404.
fn serve(count: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let body = archive();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(count) {
            let mut stream = stream.unwrap();
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap();
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
            let bomb = match path.as_str() {
                "/bomb.zip" => bomb(),
                "/many.zip" => many(),
                _ => Vec::new(),
            };
            let (head, payload): (String, &[u8]) = match path.as_str() {
                "/away" => (
                    "HTTP/1.1 302 Found\r\nLocation: http://example.invalid/x.zip\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    &[],
                ),
                "/moved" => (
                    "HTTP/1.1 302 Found\r\nLocation: /x.zip\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    &[],
                ),
                "/x.zip" => (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    &body,
                ),
                "/bomb.zip" | "/many.zip" => (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        bomb.len()
                    ),
                    &bomb,
                ),
                _ => (
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    &[],
                ),
            };
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(payload).unwrap();
        }
    });
    base
}

#[test]
fn a_loopback_zip_unpacks_with_its_members_at_the_root() {
    let base = serve(1);
    let fetched = headwater_fetch::fetch(&format!("{base}/x.zip"), None).unwrap();
    let manifest = std::fs::read_to_string(fetched.path().join("headwater-package.yml")).unwrap();
    assert_eq!(manifest, "name: acme/example\n");
    assert!(fetched.path().join("schema/kinds.yml").is_file());

    let dir = fetched.path().to_path_buf();
    drop(fetched);
    assert!(!dir.exists(), "the temporary directory outlived its handle");
}

/// Hold the file at `path` against removal until the value drops. Windows
/// refuses to delete a file that is open without sharing its deletion, which
/// is how a scanner or an indexer can hold one. Unix deletes an open file, so
/// there the hold also takes the write permission from the parent directory,
/// which refuses the removal of an entry for any user but root.
struct Held {
    file: Option<std::fs::File>,
    #[cfg(unix)]
    parent: std::path::PathBuf,
}

impl Held {
    fn new(path: &std::path::Path) -> Self {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
        let held = Held {
            file: Some(options.open(path).unwrap()),
            #[cfg(unix)]
            parent: path.parent().unwrap().to_path_buf(),
        };
        #[cfg(unix)]
        held.mode(0o555);
        held
    }

    #[cfg(unix)]
    fn mode(&self, mode: u32) {
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(&self.parent, mode).unwrap();
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        drop(self.file.take());
        #[cfg(unix)]
        self.mode(0o755);
    }
}

/// Another process can hold a file of the directory for a moment, and the
/// drop waits for it rather than leaving the directory behind.
#[test]
fn a_directory_with_a_file_held_for_a_moment_is_gone_after_the_drop() {
    let base = serve(1);
    let fetched = headwater_fetch::fetch(&format!("{base}/x.zip"), None).unwrap();
    let dir = fetched.path().parent().unwrap().to_path_buf();
    let held = Held::new(&fetched.path().join("schema/kinds.yml"));
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        drop(held);
    });
    drop(fetched);
    let gone = !dir.exists();
    release.join().unwrap();
    assert!(gone, "the temporary directory outlived its handle");
}

/// A drop that removes its directory at the first attempt does not wait. The
/// bound is the second that a drop waits in all when it goes on regardless.
#[test]
fn a_drop_with_nothing_held_does_not_wait() {
    let base = serve(1);
    let fetched = headwater_fetch::fetch(&format!("{base}/x.zip"), None).unwrap();
    let started = std::time::Instant::now();
    drop(fetched);
    let waited = started.elapsed();
    assert!(waited < std::time::Duration::from_secs(1), "{waited:?}");
}

/// The drop also waits when the artifact is gone and what is held is beside
/// it.
#[test]
fn a_file_held_beside_the_artifact_is_waited_for() {
    let base = serve(1);
    let fetched = headwater_fetch::fetch(&format!("{base}/x.zip"), None).unwrap();
    let dir = fetched.path().parent().unwrap().to_path_buf();
    std::fs::create_dir(dir.join("beside")).unwrap();
    std::fs::write(dir.join("beside/f"), b"").unwrap();
    let held = Held::new(&dir.join("beside/f"));
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        drop(held);
    });
    drop(fetched);
    let gone = !dir.exists();
    release.join().unwrap();
    assert!(gone, "the temporary directory outlived its handle");
}

/// The lock of a fetch cannot be taken until its whole directory is gone, and
/// not only the artifact. The files beside the artifact make that take long
/// enough to see.
#[test]
fn the_lock_is_kept_until_the_directory_is_gone() {
    let base = serve(1);
    let fetched = headwater_fetch::fetch(&format!("{base}/x.zip"), None).unwrap();
    let dir = fetched.path().parent().unwrap().to_path_buf();
    std::fs::create_dir(dir.join("beside")).unwrap();
    for at in 0..2000 {
        std::fs::write(dir.join(format!("beside/{at}")), b"").unwrap();
    }
    let lock = std::fs::File::open(dir.join(".lock")).unwrap();
    let start = std::sync::Arc::new(std::sync::Barrier::new(2));
    let watcher = std::thread::spawn({
        let (dir, start) = (dir.clone(), start.clone());
        move || {
            start.wait();
            while lock.try_lock().is_err() {
                std::hint::spin_loop();
            }
            dir.exists()
        }
    });
    start.wait();
    drop(fetched);
    assert!(
        !watcher.join().unwrap(),
        "the lock was free while the directory was there"
    );
}

#[test]
fn a_redirect_is_followed() {
    let base = serve(2);
    let fetched = headwater_fetch::fetch(&format!("{base}/moved"), None).unwrap();
    assert!(fetched.path().join("headwater-package.yml").is_file());
}

#[test]
fn an_error_status_is_a_transport_error_that_names_the_location() {
    let base = serve(1);
    let location = format!("{base}/missing.zip");
    let error = headwater_fetch::fetch(&location, None).unwrap_err();
    assert!(
        matches!(error, headwater_fetch::Error::Transport(_)),
        "{error}"
    );
    assert!(error.to_string().contains(&location), "{error}");
}

#[test]
fn a_redirect_from_loopback_to_plain_http_elsewhere_is_refused_before_it_is_followed() {
    let base = serve(1);
    let error = headwater_fetch::fetch(&format!("{base}/away"), None).unwrap_err();
    assert!(
        matches!(error, headwater_fetch::Error::Scheme(_)),
        "{error}"
    );
    assert!(
        error.to_string().contains("http://example.invalid/x.zip"),
        "{error}"
    );
}

#[test]
fn a_served_zip_that_unpacks_past_the_bound_is_refused() {
    let base = serve(1);
    let location = format!("{base}/bomb.zip");
    let error = headwater_fetch::fetch(&location, None).unwrap_err();
    assert!(
        matches!(error, headwater_fetch::Error::Archive(_)),
        "{error}"
    );
    assert!(error.to_string().contains(&location), "{error}");
    assert!(error.to_string().contains("67108864 bytes"), "{error}");
}

#[test]
fn a_served_zip_of_more_members_than_the_count_is_refused() {
    let base = serve(1);
    let location = format!("{base}/many.zip");
    let error = headwater_fetch::fetch(&location, None).unwrap_err();
    assert!(
        matches!(error, headwater_fetch::Error::Archive(_)),
        "{error}"
    );
    assert!(error.to_string().contains(&location), "{error}");
    assert!(
        error.to_string().contains("more than 4096 members"),
        "{error}"
    );
}

const VALUE: &str = "Bearer made-up-value";

/// The path and the `Authorization` values of each request a server read.
type Requests = std::sync::Arc<std::sync::Mutex<Vec<(String, Vec<String>)>>>;

/// A server that records each request. The path `/to/<url>`
/// answers 302 to `<url>`, `/x.zip` answers with the
/// archive, and anything else answers 401.
fn recording() -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let requests = Requests::default();
    let seen = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = Vec::new();
            let mut byte = [0_u8; 1];
            while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
                head.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&head).into_owned();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
            let values = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .filter(|(name, _)| name.eq_ignore_ascii_case("authorization"))
                .map(|(_, value)| value.trim().to_string())
                .collect();
            seen.lock().unwrap().push((path.clone(), values));
            let (status, next, body) = if let Some(next) = path.strip_prefix("/to/") {
                ("302 Found", format!("Location: {next}\r\n"), Vec::new())
            } else if path == "/x.zip" {
                ("200 OK", String::new(), archive())
            } else {
                ("401 Unauthorized", String::new(), Vec::new())
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\n{next}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .as_bytes(),
            );
            let _ = stream.write_all(&body);
        }
    });
    (base, requests)
}

fn bound(origin: &str) -> headwater_fetch::Credential {
    headwater_fetch::Credential::read(Some(VALUE.into()), Some(origin.into()))
        .unwrap()
        .unwrap()
}

/// What each request of `requests` carried, in order, and empty the record.
fn carried(requests: &Requests) -> Vec<Vec<String>> {
    requests
        .lock()
        .unwrap()
        .drain(..)
        .map(|(_, values)| values)
        .collect()
}

/// Another host, another port, the same origin at another path, and away and
/// back: the first request carries the value, and no later one does.
#[test]
fn no_redirected_request_carries_the_credential() {
    let (ours, at_ours) = recording();
    let (theirs, at_theirs) = recording();
    let by_name = ours.replace("127.0.0.1", "localhost");
    let sent = vec![VALUE.to_string()];
    let none = Vec::<String>::new();
    let credential = bound(&ours);

    for (location, on_ours, on_theirs) in [
        (format!("{ours}/x.zip"), vec![&sent], vec![]),
        (
            format!("{ours}/to/{by_name}/x.zip"),
            vec![&sent, &none],
            vec![],
        ),
        (
            format!("{ours}/to/{theirs}/x.zip"),
            vec![&sent],
            vec![&none],
        ),
        (format!("{ours}/to//x.zip"), vec![&sent, &none], vec![]),
        (
            format!("{ours}/to/{ours}/x.zip"),
            vec![&sent, &none],
            vec![],
        ),
        (
            format!("{ours}/to/{theirs}/to/{ours}/x.zip"),
            vec![&sent, &none],
            vec![&none],
        ),
        // The first request goes elsewhere, and comes back to the bound one.
        (
            format!("{theirs}/to/{ours}/x.zip"),
            vec![&none],
            vec![&none],
        ),
        (
            format!("{by_name}/to/{ours}/x.zip"),
            vec![&none, &none],
            vec![],
        ),
    ] {
        let fetched = headwater_fetch::fetch(&location, Some(&credential));
        assert!(fetched.is_ok(), "{location}: {fetched:?}");
        let (ours, theirs) = (carried(&at_ours), carried(&at_theirs));
        assert_eq!(ours.iter().collect::<Vec<_>>(), on_ours, "{location}");
        assert_eq!(theirs.iter().collect::<Vec<_>>(), on_theirs, "{location}");
    }
}

/// An address that two parsers could read as two hosts. Whatever it is taken
/// for, the server that is not the bound one never receives the value.
#[test]
fn an_address_that_reads_two_ways_gives_the_credential_to_no_other_server() {
    let (ours, at_ours) = recording();
    let (theirs, at_theirs) = recording();
    let a = ours.trim_start_matches("http://");
    let b = theirs.trim_start_matches("http://");
    let credential = bound(&ours);
    let mut reached = 0;
    for location in [
        format!("http://{a}@{b}/x.zip"),
        format!("http://{a}\\@{b}/x.zip"),
        format!("http://{a}#@{b}/x.zip"),
        format!("http://{a}?@{b}/x.zip"),
        format!("http://{a}/@{b}/x.zip"),
        format!("http://{b}#@{a}/x.zip"),
        format!("http://{b}?@{a}/x.zip"),
        format!("http://{b}/@{a}/x.zip"),
        format!("http://{b}\\@{a}/x.zip"),
        format!("http://{a}%40{b}/x.zip"),
        format!("http://{a}@{a}@{b}/x.zip"),
    ] {
        let _ = headwater_fetch::fetch(&location, Some(&credential));
        for values in carried(&at_theirs) {
            reached += 1;
            assert!(
                !values.contains(&VALUE.to_string()),
                "{location}: {values:?}"
            );
        }
    }
    assert!(reached > 0, "no address reached the other server");

    // The bound server receives it by a location in another case, once.
    carried(&at_ours);
    let upper = format!("HTTP://u:p@{a}/x.zip");
    headwater_fetch::fetch(&upper, Some(&credential)).unwrap();
    assert_eq!(carried(&at_ours), [[VALUE.to_string()]]);
}

/// A 401 says what the request carried, and it does not judge the value.
#[test]
fn a_401_names_both_variables_and_what_the_request_carried() {
    let (ours, _) = recording();
    let credential = bound(&ours);
    for (location, credential, said) in [
        (
            format!("{ours}/no"),
            Some(&credential),
            "This request carried",
        ),
        (
            format!("{ours}/to/{ours}/no"),
            Some(&credential),
            "This request did not carry",
        ),
        (format!("{ours}/no"), None, "This request did not carry"),
    ] {
        let error = headwater_fetch::fetch(&location, credential).unwrap_err();
        let text = error.to_string();
        assert!(matches!(error, headwater_fetch::Error::Transport(_)));
        for part in [
            said,
            "401",
            &format!("{ours}/no"),
            headwater_fetch::AUTHORIZATION,
            headwater_fetch::ORIGIN,
        ] {
            assert!(text.contains(part), "{location}: no {part}: {text}");
        }
        assert!(!text.contains("made-up"), "{text}");
    }
}

/// A port that is not a number: the client would connect to the default one.
#[test]
fn an_address_whose_port_is_not_a_number_is_refused_and_prints_no_password() {
    for location in [
        "http://localhost:99999/x.zip",
        "https://u:SEC/RET@localhost/x.zip",
    ] {
        let error = headwater_fetch::fetch(location, None)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("not an address this verb can read"),
            "{error}"
        );
        assert!(!error.contains("SEC") && !error.contains("RET"), "{error}");
    }
}

/// A zip whose one member is named `../x`, which no fetch unpacks.
fn outside() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    writer.start_file("../x", options).unwrap();
    writer.write_all(b"x").unwrap();
    writer.finish().unwrap().into_inner()
}

/// Serve `count` requests whose paths carry a query and an escaped mark, so
/// no path is matched whole: a path that opens `/away` answers 302 to another
/// machine over `http://`, with a signature in the target, one that opens
/// `/no` answers 401, `/nowhere` answers 302 with no target, `/text` answers
/// with a body that is no zip, `/short` closes before the body it declared,
/// `/zip` answers with the archive, `/dots` answers with [`outside`], and
/// anything else answers 404. The target
/// holds no mark: the client reads a `Location` header that is not ASCII as
/// no location at all.
fn answering(count: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let body = archive();
    let outside = outside();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(count) {
            let mut stream = stream.unwrap();
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap();
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let path = line.split_whitespace().nth(1).unwrap_or("");
            if path.starts_with("/dots") {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    outside.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(&outside).unwrap();
                continue;
            }
            if path.starts_with("/zip") {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(&body).unwrap();
                continue;
            }
            let head = if path.starts_with("/nowhere") {
                "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else if path.starts_with("/text") {
                "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nplain"
            } else if path.starts_with("/short") {
                "HTTP/1.1 200 OK\r\nContent-Length: 50\r\nConnection: close\r\n\r\nplain"
            } else if path.starts_with("/away") {
                "HTTP/1.1 302 Found\r\nLocation: http://example.invalid/a.zip?sig=SEC\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else if path.starts_with("/no") {
                "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else {
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            };
            stream.write_all(head.as_bytes()).unwrap();
        }
    });
    base
}

/// A port on this machine that nothing listens on.
fn closed() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

/// What a log must never hold: a part of a signed address, and a character
/// that moves the text of the line it is printed on. Each route to an error
/// prints the address, so each one is a row.
#[test]
fn a_loopback_host_in_capitals_is_fetched_and_no_error_prints_a_signature_or_a_mark() {
    let base = serve(1);
    let port = base.rsplit(':').next().unwrap();
    for location in [
        format!("HTTP://LOCALHOST:{port}/x.zip"),
        format!("http://LocalHost:{}/x.zip", closed()),
    ] {
        if let Err(error) = headwater_fetch::fetch(&location, None) {
            assert!(
                !matches!(error, headwater_fetch::Error::Scheme(_)),
                "{location}: {error}"
            );
        }
    }

    let ours = answering(8);
    let tail = "a\u{202e}b.zip?sig=SEC";
    let routes = [
        ("a 404", format!("{ours}/{tail}"), "404"),
        ("a 401", format!("{ours}/no/{tail}"), "401"),
        (
            "a redirect to another machine",
            format!("{ours}/away/{tail}"),
            "example.invalid",
        ),
        (
            "a redirect with no target",
            format!("{ours}/nowhere/{tail}"),
            "a redirect and no location",
        ),
        (
            "a body that is no zip",
            format!("{ours}/text/{tail}"),
            "did not answer with a zip archive",
        ),
        (
            "a body that ends early",
            format!("{ours}/short/{tail}"),
            "reading http",
        ),
        (
            "a zip with a member outside the directory",
            format!("{ours}/dots/{tail}"),
            "does not unpack",
        ),
        (
            "a port that is not a number",
            format!("http://localhost:99999/{tail}"),
            "not an address this verb can read",
        ),
        (
            "a closed port",
            format!("http://127.0.0.1:{}/{tail}", closed()),
            "/a",
        ),
        (
            "plain http to another machine",
            format!("http://example.org/{tail}"),
            "example.org/a",
        ),
    ];
    for (route, location, names) in routes {
        let text = headwater_fetch::fetch(&location, None)
            .unwrap_err()
            .to_string();
        assert!(text.contains(names), "{route}: no {names}: {text}");
        assert!(!text.contains("SEC"), "{route} prints the query: {text}");
        assert!(
            !text.contains('\u{202e}'),
            "{route} prints a raw right-to-left override: {text:?}"
        );
        assert!(
            text.contains("\\u{202e}"),
            "{route} does not print the mark as an escape: {text:?}"
        );
    }

    let fetched = headwater_fetch::fetch(&format!("{ours}/zip/{tail}"), None).unwrap();
    assert_eq!(fetched.source(), format!("{ours}/zip/a\\u{{202e}}b.zip"));

    // The line for a withheld credential prints the address as each error
    // does. The password here holds a `/`, so the line prints the address
    // and not the origin alone.
    let line = bound("https://good.example")
        .withheld("https://user:123/45@h.example/a\u{202e}b.zip")
        .unwrap();
    assert!(
        line.contains("\\u{202e}"),
        "the withheld line does not print the mark as an escape: {line:?}"
    );
    assert!(
        !line.contains('\u{202e}'),
        "the withheld line prints a raw right-to-left override: {line:?}"
    );
}
