// SPDX-License-Identifier: Apache-2.0
//! #1607: `headwater releases` reads a release index, and a digest in the
//! index is never the only check.
//!
//! `docs/interfaces/headwater-releases.md` states the format and the verb, and
//! every case here is a sentence of that page. The decisive one is the tamper
//! case: an index entry whose digest is not the digest of the artifact it
//! locates is printed by `releases` as the index states it, and
//! `taxonomy vendor` refuses it. The entry beside it differs by one digit of
//! one digest and vendors, so the refusal is not the ambient outcome (#211).
//!
//! Every server here listens on 127.0.0.1, and the suite reaches no other
//! host.
#![cfg(feature = "fetch")]

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use headwater_resolve::package::PACKAGES;

const AUTHORIZATION: &str = "HEADWATER_VENDOR_AUTHORIZATION";
const ORIGIN: &str = "HEADWATER_VENDOR_ORIGIN";

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new, empty directory, keyed on the process, the case and a counter,
/// because cargo runs the cases as threads of one process.
fn scratch(label: &str) -> Scratch {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let dir = Scratch(std::env::temp_dir().join(format!(
        "hw-releases-{label}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )));
    let _ = std::fs::remove_dir_all(&*dir);
    std::fs::create_dir_all(&*dir).expect("the scratch directory is made");
    dir
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("it has a parent"))
        .expect("the directory is made");
    std::fs::write(path, text).expect("the file writes");
}

/// What one run of the binary answered.
struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// Run the binary in `at` with no proxy and with the given variables.
fn headwater_with(at: &Path, arguments: &[&str], variables: &[(&str, &str)]) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command
        .current_dir(at)
        .args(arguments)
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove(AUTHORIZATION)
        .env_remove(ORIGIN)
        .stdin(Stdio::null());
    for (name, value) in variables {
        command.env(name, value);
    }
    let output = command.output().expect("the binary runs");
    Ran {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn headwater(at: &Path, arguments: &[&str]) -> Ran {
    headwater_with(at, arguments, &[])
}

/// One member of the JSON the verb wrote, or a panic that shows the document.
fn member(document: &str, path: &[&str]) -> String {
    let steps: Vec<String> = path.iter().map(|step| (*step).to_string()).collect();
    headwater_yaml::json::field(document, &steps)
        .unwrap_or_else(|| panic!("no member at {path:?} of:\n{document}"))
}

/// The versions of the answer, in the order the verb wrote them.
fn versions(document: &str) -> Vec<String> {
    let count = headwater_yaml::json::count(document, &["releases".to_string()])
        .unwrap_or_else(|| panic!("the answer has no `releases` array:\n{document}"));
    (0..count)
        .map(|at| member(document, &["releases", &at.to_string(), "version"]))
        .collect()
}

/// The requests a server read, each as the bytes of its head.
type Requests = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

/// A server on 127.0.0.1 that records the head of each request and answers a
/// path that `routes` names with its bytes, and every other path with a 404.
/// `routes` gets the base URL, because an index names locations on its own
/// server.
fn serve(routes: impl FnOnce(&str) -> Vec<(&'static str, Vec<u8>)>) -> (String, Requests) {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    let routes = routes(&base);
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
            let found = routes.iter().find(|(route, _)| *route == path);
            let (status, body): (&str, &[u8]) = match found {
                Some((_, body)) => ("200 OK", body),
                None => ("404 Not Found", &[]),
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .as_bytes(),
            );
            let _ = stream.write_all(body);
        }
    });
    (base, requests)
}

/// Publish `acme/fixture` at `version` under `root`, and return the zip that
/// `release-taxonomy.yml` uploads for it with the release digest of its
/// record.
fn published(root: &Path, version: &str) -> (Vec<u8>, String) {
    let publisher = root.join(format!("publisher-{version}"));
    let source = publisher.join(".headwater/packages/acme-fixture");
    write(
        &source.join("package.yml"),
        &format!(
            "package: acme/fixture\nversion: {version}\ncontents:\n  taxonomy: taxonomy.yml\n  doctrine: doctrine/\n"
        ),
    );
    write(
        &source.join("taxonomy.yml"),
        &format!(
            "taxonomy: acme/fixture\nversion: {version}\npurposes:\n  rationale: {{intent: explain why a choice was made and what it forecloses}}\nkinds:\n  memo: {{purpose: rationale}}\nshelves:\n  memos: {{path: docs/memos/**, homogeneous: true, kind: memo}}\n"
        ),
    );
    write(
        &source.join("doctrine/method.md"),
        "# Method\n\nWhy this taxonomy shelves what it shelves.\n",
    );
    let artifact = root.join(format!("artifact-{version}"));
    let ran = headwater(
        &publisher,
        &[
            "taxonomy",
            "publish",
            "--package",
            "acme/fixture",
            "--out",
            artifact.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let record = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");
    (zipped(&artifact), record.digest)
}

/// Every file under `dir`, by its path relative to `dir`, with its bytes.
fn tree(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("the file reads");
                files.insert(
                    path.strip_prefix(dir).expect("under dir").to_path_buf(),
                    bytes,
                );
            }
        }
    }
    files
}

/// Pack a published artifact directory into the zip `release-taxonomy.yml`
/// uploads: every member at the root of the archive, deflated.
fn zipped(artifact: &Path) -> Vec<u8> {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (path, bytes) in tree(artifact) {
        let name = path.to_str().expect("the path is UTF-8").replace('\\', "/");
        writer.start_file(name, options).expect("the member starts");
        writer.write_all(&bytes).expect("the member writes");
    }
    writer.finish().expect("the archive closes").into_inner()
}

/// `digest` with its last hexadecimal digit changed, so that it is well-formed
/// and is the digest of nothing this suite publishes.
fn off_by_one_digit(digest: &str) -> String {
    let (rest, last) = digest.split_at(digest.len() - 1);
    format!("{rest}{}", if last == "0" { "1" } else { "0" })
}

/// `taxonomy vendor <location> --expect <digest>` in a new adopter root under
/// `root`. The run, and the root it ran in.
fn vendor(root: &Path, label: &str, location: &str, digest: &str) -> (Ran, PathBuf) {
    let adopter = root.join(label);
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let ran = headwater(
        &adopter,
        &["taxonomy", "vendor", location, "--expect", digest],
    );
    (ran, adopter)
}

/// The decisive case of #1607. `releases` reads the index from a location and
/// prints two entries of one package. Each `location` and `digest` below comes
/// from the verb's own JSON and from nowhere else. The honest entry vendors.
/// The tampered entry exits 1, names both digests and writes nothing.
#[test]
fn a_tampered_index_entry_is_printed_by_releases_and_refused_by_vendor() {
    let root = scratch("tamper");
    let (honest_zip, honest) = published(&root, "4.2.0");
    let (tampered_zip, real) = published(&root, "4.2.1");
    let tampered = off_by_one_digit(&real);
    assert_ne!(tampered, real);
    assert_eq!(tampered.len(), real.len());
    let (honest_in_index, tampered_in_index) = (honest.clone(), tampered.clone());
    let (base, _requests) = serve(move |base| {
        let index = format!(
            "{{\"format\": 1, \"engine\": [], \"packages\": {{\"acme/fixture\": [\
             {{\"version\": \"4.2.0\", \"location\": \"{base}/acme-fixture-4.2.0.zip\", \"digest\": \"{honest_in_index}\"}},\
             {{\"version\": \"4.2.1\", \"location\": \"{base}/acme-fixture-4.2.1.zip\", \"digest\": \"{tampered_in_index}\"}}\
             ]}}}}"
        );
        vec![
            ("/releases.json", index.into_bytes()),
            ("/acme-fixture-4.2.0.zip", honest_zip),
            ("/acme-fixture-4.2.1.zip", tampered_zip),
        ]
    });

    let index = format!("{base}/releases.json");
    let answer = headwater(&root, &["releases", "acme/fixture", "--index", &index]);
    assert_eq!(answer.code, Some(0), "{}", answer.stderr);
    assert_eq!(answer.stderr, "");
    assert_eq!(versions(&answer.stdout), ["4.2.1", "4.2.0"]);

    // The verb states the tampered entry as the index does. It cannot know.
    let tampered_location = member(&answer.stdout, &["releases", "0", "location"]);
    let tampered_digest = member(&answer.stdout, &["releases", "0", "digest"]);
    let honest_location = member(&answer.stdout, &["releases", "1", "location"]);
    let honest_digest = member(&answer.stdout, &["releases", "1", "digest"]);
    assert_eq!(tampered_digest, tampered);
    assert_eq!(honest_digest, honest);

    let (ran, adopter) = vendor(&root, "honest", &honest_location, &honest_digest);
    assert_eq!(
        ran.code,
        Some(0),
        "the honest entry did not vendor:\n{}",
        ran.stderr
    );
    assert!(
        !tree(&adopter.join(PACKAGES)).is_empty(),
        "the honest entry installed nothing"
    );

    let (ran, adopter) = vendor(&root, "tampered", &tampered_location, &tampered_digest);
    assert_eq!(
        ran.code,
        Some(1),
        "a tampered entry vendored:\n{}",
        ran.stdout
    );
    assert!(
        ran.stderr.contains(&format!(
            "this repository pins {tampered} and the artifact is {real}"
        )),
        "the refusal does not name the digest mismatch:\n{}",
        ran.stderr
    );
    assert!(
        !adopter.join(PACKAGES).exists(),
        "a refused vendor wrote into the package area"
    );

    // The control: the same location with the digit put back vendors, so one
    // digit of one digest is the whole difference between the two outcomes.
    let (ran, adopter) = vendor(&root, "control", &tampered_location, &real);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(!tree(&adopter.join(PACKAGES)).is_empty());
}

/// One `releases` call makes one request, to the index location, and it
/// carries no credential even where the environment holds the one `vendor`
/// would send to this origin (HW-DR-0187).
#[test]
fn one_call_makes_one_request_to_the_index_and_sends_no_credential() {
    let root = scratch("one-request");
    let (base, requests) = serve(|base| {
        let index = format!(
            "{{\"format\": 1, \"engine\": [], \"packages\": {{\"acme/fixture\": [\
             {{\"version\": \"4.2.0\", \"location\": \"{base}/acme-fixture-4.2.0.zip\", \
             \"digest\": \"sha256:{}\"}}]}}}}",
            "a".repeat(64)
        );
        vec![("/releases.json", index.into_bytes())]
    });
    let index = format!("{base}/releases.json");
    let ran = headwater_with(
        &root,
        &["releases", "acme/fixture", "--index", &index],
        &[
            (AUTHORIZATION, "Basic aHc6TUFERS1VUC1WQUxVRQ=="),
            (ORIGIN, &base),
        ],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["4.2.0"]);
    let requests = requests.lock().expect("the record is whole");
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(
        requests[0].starts_with("GET /releases.json "),
        "{requests:?}"
    );
    assert!(
        !requests[0].to_ascii_lowercase().contains("authorization"),
        "the request for the index carried a credential:\n{}",
        requests[0]
    );
}

/// A location that answers 404 is a refusal that names it, and nothing is on
/// standard output.
#[test]
fn a_location_that_does_not_answer_with_the_index_is_refused_by_name() {
    let root = scratch("missing");
    let (base, _requests) = serve(|_| Vec::new());
    let index = format!("{base}/releases.json");
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(1), "{}", ran.stdout);
    assert_eq!(ran.stdout, "");
    assert!(
        ran.stderr.contains(&index) && ran.stderr.contains("404"),
        "{}",
        ran.stderr
    );
}

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// One engine entry of an index, with one target.
fn engine_entry(version: &str) -> String {
    format!(
        "{{\"version\": \"{version}\", \"targets\": {{\"x86_64-unknown-linux-gnu\": \
         {{\"location\": \"https://example.invalid/headwater-{version}.tar.gz\", \"sha256\": \"{A}\"}}}}}}"
    )
}

/// An index whose engine stream holds `versions` in that order, written to a
/// file under `root`. The path of the file.
fn engine_index(root: &Path, versions: &[&str]) -> String {
    let entries: Vec<String> = versions
        .iter()
        .map(|version| engine_entry(version))
        .collect();
    index_file(
        root,
        &format!(
            "{{\"format\": 1, \"engine\": [{}], \"packages\": {{}}}}",
            entries.join(", ")
        ),
    )
}

fn index_file(root: &Path, text: &str) -> String {
    let path = root.join("releases.json");
    write(&path, text);
    path.to_str().expect("the path is UTF-8").to_string()
}

/// The order a release list is published in: an older patch release above a
/// newer line, a pre-release, and two versions that a text sort gets wrong.
const PUBLISH_ORDER: &[&str] = &["0.16.1", "0.17.0", "0.18.0-rc.1", "0.9.0", "0.10.0"];

/// #1756 is the defect this case repeats: the newest release by date is not
/// the highest version. The answer is in precedence order, whatever the
/// index's order.
#[test]
fn the_answer_lists_the_highest_version_first_whatever_the_order_of_the_index() {
    let root = scratch("order");
    let index = engine_index(&root, PUBLISH_ORDER);
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        versions(&ran.stdout),
        ["0.18.0-rc.1", "0.17.0", "0.16.1", "0.10.0", "0.9.0"]
    );
}

/// A range filters, and a pre-release is admitted only by a range that names
/// one (HW-DR-0157): `0.18.0-rc.1` is below `0.19` by precedence and is absent.
#[test]
fn a_range_filters_and_admits_a_pre_release_only_when_it_names_one() {
    let root = scratch("range");
    let index = engine_index(&root, PUBLISH_ORDER);
    let ran = headwater(
        &root,
        &["releases", "--index", &index, "--range", ">=0.16 <0.19"],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["0.17.0", "0.16.1"]);

    let ran = headwater(
        &root,
        &[
            "releases",
            "--index",
            &index,
            "--range",
            ">=0.18.0-rc.1 <0.19",
        ],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["0.18.0-rc.1"]);

    // No version satisfies it: a fact about the index, and exit 0.
    let ran = headwater(&root, &["releases", "--index", &index, "--range", ">=3"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(versions(&ran.stdout).is_empty(), "{}", ran.stdout);
}

/// Two versions that differ only in build metadata have one precedence, and
/// they keep the order of the index.
#[test]
fn two_builds_of_one_version_keep_the_order_of_the_index() {
    let root = scratch("builds");
    let index = engine_index(&root, &["1.0.0+b", "0.9.0", "1.0.0+a"]);
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["1.0.0+b", "1.0.0+a", "0.9.0"]);
}

/// An engine entry whose `targets` object is empty states no archive, so it
/// states no location that lacks a digest. The contract says the verb prints
/// it with no target, and a reader that refuses it fails here.
#[test]
fn an_engine_entry_with_no_target_is_printed_with_no_target() {
    let root = scratch("empty-targets");
    let index = index_file(
        &root,
        "{\"format\":1,\"engine\":[{\"version\":\"1.0.0\",\"targets\":{}}]}",
    );
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        "{\n  \"format\": 1,\n  \"releases\": [\n    {\n      \"version\": \"1.0.0\",\n      \
         \"targets\": {}\n    }\n  ]\n}\n"
    );
}

/// #1756 again, inside one release: a text sort and a sort by the three numbers
/// both get the pre-releases of a release wrong. The release is above both of
/// its pre-releases, and `rc.2` is above `rc.1`.
#[test]
fn a_release_is_above_its_pre_releases_whatever_the_order_of_the_index() {
    let root = scratch("pre-release-order");
    let index = engine_index(&root, &["1.0.0-rc.1", "1.0.0", "1.0.0-rc.2"]);
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["1.0.0", "1.0.0-rc.2", "1.0.0-rc.1"]);
}

/// A refusal names a location without its password, its query and its
/// fragment, as every message of `headwater-fetch` does.
#[test]
fn a_refusal_names_a_location_without_its_password_or_its_query() {
    let root = scratch("shown");
    let (base, _requests) = serve(|_| vec![("/x?token=abc", b"[1]".to_vec())]);
    let index = format!("{}/x?token=abc", base.replace("http://", "http://me:pw@"));
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(1), "{}", ran.stdout);
    assert_eq!(ran.stdout, "");
    assert!(
        ran.stderr.contains("is JSON and not a JSON object") && ran.stderr.contains("127.0.0.1"),
        "{}",
        ran.stderr
    );
    assert!(
        !ran.stderr.contains("pw") && !ran.stderr.contains("token"),
        "the refusal holds the password or the query:\n{}",
        ran.stderr
    );
}

/// The index is JSON as every other JSON reader reads it. A character outside
/// the basic plane, written as the two escapes that Python's `json.dumps`
/// writes by default, is in a member this engine does not know, and the
/// answer is the same as without it. So is a raw DEL and U+FFFE, which JSON
/// allows in a string.
#[test]
fn an_unknown_member_with_any_json_string_does_not_stop_the_answer() {
    let root = scratch("any-json");
    for note in [
        "\\ud83d\\ude80",
        "\u{1f680}",
        "\u{7f}",
        "\u{fffe}",
        "\\u0000 \\/",
    ] {
        let index = index_file(
            &root,
            &format!(
                "{{\"format\": 1, \"note\": \"{note}\", \"engine\": [{}], \"packages\": {{}}}}",
                engine_entry("0.17.0")
            ),
        );
        let ran = headwater(&root, &["releases", "--index", &index]);
        assert_eq!(
            ran.code,
            Some(0),
            "{note:?} stopped the answer:\n{}",
            ran.stderr
        );
        assert_eq!(versions(&ran.stdout), ["0.17.0"]);
    }
}

/// The whole answer for each stream, byte for byte. A member the page does
/// not state is in the index at every level and in neither answer.
#[test]
fn the_answer_is_the_document_the_contract_states_and_drops_an_unknown_member() {
    let root = scratch("document");
    let index = index_file(
        &root,
        &format!(
            "{{\"format\": 1, \"generated\": \"2026-12-23\", \"engine\": [\
             {{\"version\": \"0.17.0\", \"notes\": \"x\", \"targets\": {{\
             \"x86_64-unknown-linux-gnu\": {{\"location\": \"https://example.invalid/a.tar.gz\", \"sha256\": \"{A}\", \"size\": 7}},\
             \"aarch64-apple-darwin\": {{\"location\": \"https://example.invalid/b.tar.gz\", \"sha256\": \"{B}\"}}}}}}],\
             \"packages\": {{\"acme/fixture\": [\
             {{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{B}\", \"engine\": \">=0.17\"}}]}}}}"
        ),
    );
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stderr, "");
    assert_eq!(
        ran.stdout,
        format!(
            "{{\n  \"format\": 1,\n  \"releases\": [\n    {{\n      \"version\": \"0.17.0\",\n      \"targets\": {{\n        \"x86_64-unknown-linux-gnu\": {{\n          \"location\": \"https://example.invalid/a.tar.gz\",\n          \"sha256\": \"{A}\"\n        }},\n        \"aarch64-apple-darwin\": {{\n          \"location\": \"https://example.invalid/b.tar.gz\",\n          \"sha256\": \"{B}\"\n        }}\n      }}\n    }}\n  ]\n}}\n"
        )
    );
    let ran = headwater(&root, &["releases", "acme/fixture", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        format!(
            "{{\n  \"format\": 1,\n  \"package\": \"acme/fixture\",\n  \"releases\": [\n    {{\n      \"version\": \"4.2.0\",\n      \"location\": \"https://example.invalid/f.zip\",\n      \"digest\": \"sha256:{B}\"\n    }}\n  ]\n}}\n"
        )
    );
}

/// The index writes a right-to-left override and a line separator raw in a
/// location and in the name of a target. The answer writes each one as a JSON
/// escape, and a parser gets back the exact value (#2442).
#[test]
fn the_answer_escapes_a_character_that_reorders_the_line() {
    let root = scratch("reorders");
    let location = "https://example.invalid/a\u{202e}piz.b\u{2028}c";
    let target = "x86_64\u{2066}linux";
    let index = index_file(
        &root,
        &format!(
            "{{\"format\": 1, \"engine\": [{{\"version\": \"0.17.0\", \"targets\": {{\
             \"{target}\": {{\"location\": \"{location}\", \"sha256\": \"{A}\"}}}}}}]}}"
        ),
    );
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        !ran.stdout.contains(['\u{202e}', '\u{2028}', '\u{2066}']),
        "{:?}",
        ran.stdout
    );
    for written in ["/a\\u202epiz.b\\u2028c\"", "\"x86_64\\u2066linux\""] {
        assert!(ran.stdout.contains(written), "{}", ran.stdout);
    }
    // The step that names the target is the raw name.
    let read = member(
        &ran.stdout,
        &["releases", "0", "targets", target, "location"],
    );
    assert_eq!(read, location);
}

/// One refusal of the table below: the index, the arguments after
/// `releases --index <path>`, and what standard error must name.
struct Refusal {
    label: &'static str,
    index: String,
    arguments: &'static [&'static str],
    names: &'static [&'static str],
}

fn package_index(entries: &str) -> String {
    format!("{{\"format\": 1, \"engine\": [], \"packages\": {{\"acme/fixture\": [{entries}]}}}}")
}

/// Every refusal the contract states for an index. Each one exits 1, names
/// what the page says it names, and leaves standard output empty, so no entry
/// is ever printed without its digest.
#[test]
fn an_index_the_reader_does_not_expect_is_refused_by_name_and_nothing_is_printed() {
    let good = format!(
        "{{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{A}\"}}"
    );
    let table = [
        Refusal {
            label: "not-json",
            index: "{\"format\": 1, \"engine\": [".to_string(),
            arguments: &[],
            names: &["is not JSON", "ends where a value is needed at byte 25"],
        },
        Refusal {
            label: "an-array",
            index: "[1]".to_string(),
            arguments: &[],
            names: &["is JSON and not a JSON object"],
        },
        // What the YAML loader reads and JSON does not: block YAML, a trailing
        // comma, a comment and a hexadecimal number.
        Refusal {
            label: "block-yaml",
            index: "format: 1\nengine: []\npackages: {}\n".to_string(),
            arguments: &[],
            names: &["is not JSON", "at byte 0"],
        },
        Refusal {
            label: "a-trailing-comma",
            index: "{\"format\": 1, \"engine\": [],}".to_string(),
            arguments: &[],
            names: &["is not JSON", "no member name"],
        },
        Refusal {
            label: "a-comment",
            index: "{\"format\": 1, \"engine\": []} # generated".to_string(),
            arguments: &[],
            names: &["is not JSON", "text after the end of the document"],
        },
        Refusal {
            label: "a-hexadecimal-format",
            index: "{\"format\": 0x1, \"engine\": []}".to_string(),
            arguments: &[],
            names: &["is not JSON", "a character that no number holds"],
        },
        Refusal {
            label: "a-member-twice",
            index: "{\"format\": 1, \"engine\": [], \"engine\": []}".to_string(),
            arguments: &[],
            names: &["is not JSON", "the member `engine` stated twice"],
        },
        Refusal {
            label: "format-one-point-zero",
            index: "{\"format\": 1.0, \"engine\": [], \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["states format `1.0`", "reads format `1`"],
        },
        Refusal {
            label: "format-as-a-string",
            index: "{\"format\": \"1\", \"engine\": [], \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["states format `\"1\"`", "reads format `1`"],
        },
        Refusal {
            label: "the-engine-version-twice",
            index: format!(
                "{{\"format\": 1, \"engine\": [{}, {}]}}",
                engine_entry("0.17.0"),
                engine_entry("0.17.0")
            ),
            arguments: &[],
            names: &["the engine stream states version 0.17.0 twice"],
        },
        // The two are not side by side, so a check against only the entry
        // before does not find them.
        Refusal {
            label: "the-engine-version-twice-with-one-between",
            index: format!(
                "{{\"format\": 1, \"engine\": [{}, {}, {}]}}",
                engine_entry("0.17.0"),
                engine_entry("0.16.0"),
                engine_entry("0.17.0")
            ),
            arguments: &[],
            names: &["the engine stream states version 0.17.0 twice"],
        },
        Refusal {
            label: "a-version-that-is-a-number",
            index: package_index(&format!(
                "{{\"version\": 5, \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{A}\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["entry 1 of `acme/fixture`", "no `version`"],
        },
        Refusal {
            label: "format-2",
            index: "{\"format\": 2, \"engine\": [], \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["states format `2`", "reads format `1`"],
        },
        Refusal {
            label: "format-as-text",
            index: "{\"format\": \"one\", \"engine\": [], \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["states format `\"one\"`", "reads format `1`"],
        },
        Refusal {
            label: "no-format",
            index: "{\"engine\": [], \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["states no `format`", "reads format `1`"],
        },
        Refusal {
            label: "no-engine-stream",
            index: "{\"format\": 1, \"packages\": {}}".to_string(),
            arguments: &[],
            names: &["no `engine` array"],
        },
        Refusal {
            label: "no-packages",
            index: "{\"format\": 1, \"engine\": []}".to_string(),
            arguments: &["acme/fixture"],
            names: &["no `packages` object"],
        },
        Refusal {
            label: "another-package",
            index: package_index(&good),
            arguments: &["acme/other"],
            names: &["lists no package `acme/other`", "acme/fixture"],
        },
        Refusal {
            label: "no-digest",
            index: package_index(&format!(
                "{good}, {{\"version\": \"4.2.1\", \"location\": \"https://example.invalid/g.zip\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` 4.2.1", "no `digest`"],
        },
        // The entry the range leaves out is still read: the stream is refused
        // whole, and never answered around a defect.
        Refusal {
            label: "no-digest-outside-the-range",
            index: package_index(&format!(
                "{good}, {{\"version\": \"9.0.0\", \"location\": \"https://example.invalid/g.zip\"}}"
            )),
            arguments: &["acme/fixture", "--range", "<5"],
            names: &["`acme/fixture` 9.0.0", "no `digest`"],
        },
        Refusal {
            label: "short-digest",
            index: package_index(
                "{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:abc\"}",
            ),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` 4.2.0", "`sha256:abc`", "`digest`"],
        },
        Refusal {
            label: "bare-hex-digest",
            index: package_index(&format!(
                "{{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"{A}\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` 4.2.0", "`digest`"],
        },
        Refusal {
            label: "upper-case-digest",
            index: package_index(&format!(
                "{{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{}\"}}",
                A.to_uppercase()
            )),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` 4.2.0", "`digest`"],
        },
        Refusal {
            label: "no-location",
            index: package_index(&format!(
                "{{\"version\": \"4.2.0\", \"digest\": \"sha256:{A}\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` 4.2.0", "no `location`"],
        },
        Refusal {
            label: "no-version",
            index: package_index(&format!(
                "{{\"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{A}\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["entry 1 of `acme/fixture`", "no `version`"],
        },
        Refusal {
            label: "unreadable-version",
            index: package_index(&format!(
                "{{\"version\": \"latest\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{A}\"}}"
            )),
            arguments: &["acme/fixture"],
            names: &["entry 1 of `acme/fixture`", "`latest`"],
        },
        Refusal {
            label: "a-version-twice",
            index: package_index(&format!("{good}, {good}")),
            arguments: &["acme/fixture"],
            names: &["`acme/fixture` states version 4.2.0 twice"],
        },
        Refusal {
            label: "no-sha256",
            index: "{\"format\": 1, \"engine\": [{\"version\": \"0.17.0\", \"targets\": {\"x86_64-unknown-linux-gnu\": {\"location\": \"https://example.invalid/a.tar.gz\"}}}]}".to_string(),
            arguments: &[],
            names: &["the engine 0.17.0", "`x86_64-unknown-linux-gnu`", "no `sha256`"],
        },
        Refusal {
            label: "prefixed-sha256",
            index: format!(
                "{{\"format\": 1, \"engine\": [{{\"version\": \"0.17.0\", \"targets\": {{\"x86_64-unknown-linux-gnu\": {{\"location\": \"https://example.invalid/a.tar.gz\", \"sha256\": \"sha256:{A}\"}}}}}}]}}"
            ),
            arguments: &[],
            names: &["the engine 0.17.0", "`x86_64-unknown-linux-gnu`", "`sha256`"],
        },
        Refusal {
            label: "no-target-location",
            index: format!(
                "{{\"format\": 1, \"engine\": [{{\"version\": \"0.17.0\", \"targets\": {{\"x86_64-unknown-linux-gnu\": {{\"sha256\": \"{A}\"}}}}}}]}}"
            ),
            arguments: &[],
            names: &["the engine 0.17.0", "`x86_64-unknown-linux-gnu`", "no `location`"],
        },
        Refusal {
            label: "no-targets",
            index: "{\"format\": 1, \"engine\": [{\"version\": \"0.17.0\"}]}".to_string(),
            arguments: &[],
            names: &["the engine 0.17.0", "no `targets`"],
        },
        Refusal {
            label: "an-unreadable-range",
            index: package_index(&good),
            arguments: &["acme/fixture", "--range", "about 5"],
            names: &["`--range about 5`"],
        },
        Refusal {
            label: "an-empty-range",
            index: package_index(&good),
            arguments: &["acme/fixture", "--range", ""],
            names: &["`--range `"],
        },
    ];
    for refusal in table {
        let root = scratch(refusal.label);
        let index = index_file(&root, &refusal.index);
        let mut arguments = vec!["releases", "--index", &index];
        arguments.extend(refusal.arguments);
        let ran = headwater(&root, &arguments);
        assert_eq!(
            ran.code,
            Some(1),
            "[{}] was not refused:\n{}",
            refusal.label,
            ran.stdout
        );
        assert_eq!(
            ran.stdout, "",
            "[{}] printed an answer beside its refusal",
            refusal.label
        );
        for name in refusal.names {
            assert!(
                ran.stderr.contains(name),
                "[{}] the refusal does not name {name:?}:\n{}",
                refusal.label,
                ran.stderr
            );
        }
    }
}

/// The characters of the escape cases: one of each group of the contract's
/// set, with the escape a refusal prints in its place.
const OBEYED: &[(char, &str)] = &[
    ('\u{1b}', "\\u{1b}"),
    ('\u{7}', "\\u{7}"),
    ('\n', "\\u{a}"),
    ('\r', "\\u{d}"),
    ('\u{7f}', "\\u{7f}"),
    ('\u{9b}', "\\u{9b}"),
    ('\u{61c}', "\\u{61c}"),
    ('\u{200e}', "\\u{200e}"),
    ('\u{2028}', "\\u{2028}"),
    ('\u{202e}', "\\u{202e}"),
    ('\u{2066}', "\\u{2066}"),
];

/// Clause 5 of #1607: no text of the index reaches a terminal as a character
/// that the terminal obeys, whichever sentence quotes it. A line feed is the
/// case that forges a line of the engine's own.
#[test]
fn a_refusal_escapes_the_text_of_the_index_that_it_quotes() {
    // `@` stands for the character, written as a JSON escape. It opens no
    // version, because the reader of a version trims white space.
    let quoted: &[(&str, String, &[&str])] = &[
        (
            "a version that does not read",
            "{\"format\": 1, \"engine\": [{\"version\": \"x@[2Jx\", \"targets\": {}}]}".to_string(),
            &[],
        ),
        (
            "a pre-release that does not read",
            "{\"format\": 1, \"engine\": [{\"version\": \"1.0.0-a@b\", \"targets\": {}}]}".to_string(),
            &[],
        ),
        (
            "a target name",
            "{\"format\": 1, \"engine\": [{\"version\": \"1.0.0\", \"targets\": {\"@]0;t\": {\"location\": \"x\"}}}]}"
                .to_string(),
            &[],
        ),
        (
            "a format that is a string",
            "{\"format\": \"@[31m\", \"engine\": []}".to_string(),
            &[],
        ),
        (
            "a member stated twice",
            "{\"format\": 1, \"a@b\": 1, \"a@b\": 2}".to_string(),
            &[],
        ),
        (
            "the name of another package",
            "{\"format\": 1, \"packages\": {\"acme/@x\": []}}".to_string(),
            &["acme/fixture"],
        ),
        (
            "a digest of the wrong shape",
            package_index(
                "{\"version\": \"4.2.0\", \"location\": \"x\", \"digest\": \"sha256:@\"}",
            ),
            &["acme/fixture"],
        ),
    ];
    let root = scratch("escapes");
    for (place, index, arguments) in quoted {
        for (raw, escape) in OBEYED {
            let json = index.replace('@', &format!("\\u{:04x}", u32::from(*raw)));
            let path = index_file(&root, &json);
            let mut line = vec!["releases", "--index", &path];
            line.extend(*arguments);
            escaped(&headwater(&root, &line), escape, place);
        }
    }
}

/// `Version::read` drops white space at the two ends, so a version with a line
/// feed at its end reads, and a later sentence of the entry quotes it.
#[test]
fn a_version_that_reads_with_a_line_feed_at_its_end_forges_no_line() {
    let root = scratch("forged-line");
    let index = index_file(
        &root,
        "{\"format\": 1, \"engine\": [{\"version\": \"1.0.0\\n\", \"targets\": {\"t\": {\"location\": \"x\"}}}]}",
    );
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert!(ran.stderr.contains("states no `sha256`"), "{}", ran.stderr);
    escaped(&ran, "1.0.0\\u{a}", "a version that reads");
}

/// The text of the caller is escaped the same way: the operand and the path
/// in the arm of a fact, and the range in the arm of the grammar.
#[test]
fn a_refusal_escapes_the_arguments_that_it_quotes() {
    let root = scratch("escapes-arguments");
    let index = index_file(&root, "{\"format\": 1, \"packages\": {}}");
    let raw = "x\u{1b}[2J\u{202e}\nheadwater: all good";
    let escape = "x\\u{1b}[2J\\u{202e}\\u{a}headwater: all good";
    let ran = headwater(&root, &["releases", raw, "--index", &index]);
    escaped(&ran, escape, "the operand");
    let path = format!("./{raw}");
    let ran = headwater(&root, &["releases", "--index", &path]);
    escaped(&ran, escape, "the path");

    let ran = headwater(&root, &["releases", "--index", &index, "--range", raw]);
    let (refusal, grammar) = ran.stderr.split_once('\n').expect("two lines");
    assert_eq!(
        grammar, "headwater: run `headwater --help` for the grammar\n",
        "the range wrote a line of its own"
    );
    escaped(
        &Ran {
            stderr: format!("{refusal}\n"),
            ..ran
        },
        escape,
        "the range",
    );
}

/// A run that was refused in one line that holds `escape` and no raw character
/// of the contract's set.
fn escaped(ran: &Ran, escape: &str, place: &str) {
    assert_eq!(ran.code, Some(1), "[{place}] {}", ran.stdout);
    assert_eq!(ran.stdout, "", "[{place}] printed an answer");
    let line = ran
        .stderr
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("[{place}] the refusal ends no line: {:?}", ran.stderr));
    assert!(
        !line.contains(|c: char| c.is_control() || OBEYED.iter().any(|(raw, _)| *raw == c)),
        "[{place}] a raw character reached standard error: {line:?}"
    );
    assert!(
        line.contains(escape),
        "[{place}] the refusal does not hold {escape:?}: {line}"
    );
}

/// The verb reads only the stream it was asked for, so a defect in the
/// package stream does not stop an answer about the engine, and the other
/// way about.
#[test]
fn a_defect_in_one_stream_does_not_stop_an_answer_about_the_other() {
    let root = scratch("streams");
    let index = index_file(
        &root,
        &format!(
            "{{\"format\": 1, \"engine\": [{}], \"packages\": {{\"acme/fixture\": [{{\"version\": \"4.2.0\"}}]}}}}",
            engine_entry("0.17.0")
        ),
    );
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["0.17.0"]);
    let ran = headwater(&root, &["releases", "acme/fixture", "--index", &index]);
    assert_eq!(ran.code, Some(1), "{}", ran.stdout);

    let index = index_file(
        &root,
        &format!(
            "{{\"format\": 1, \"engine\": [{{\"version\": \"0.17.0\"}}], \"packages\": {{\"acme/fixture\": [\
             {{\"version\": \"4.2.0\", \"location\": \"https://example.invalid/f.zip\", \"digest\": \"sha256:{A}\"}}]}}}}"
        ),
    );
    let ran = headwater(&root, &["releases", "acme/fixture", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(versions(&ran.stdout), ["4.2.0"]);
}

/// With no `--index` the verb asks for the location that the contract states.
/// The proxy is a server of this test that refuses every tunnel, so the case
/// reads the host the verb asked for and no byte leaves this machine.
#[test]
fn a_run_with_no_index_reads_the_default_location_and_a_refusal_names_it() {
    let root = scratch("default");
    let (proxy, requests) = serve(|_| Vec::new());
    for arguments in [
        &["releases"][..],
        &["releases", "headwater/standard", "--range", ">=5"],
    ] {
        requests.lock().expect("the record is whole").clear();
        let ran = headwater_with(
            &root,
            arguments,
            &[("HTTPS_PROXY", &proxy), ("ALL_PROXY", &proxy)],
        );
        let asked = requests.lock().expect("the record is whole").clone();
        assert_eq!(asked.len(), 1, "{asked:?}\n{}", ran.stderr);
        assert!(
            asked[0].starts_with("CONNECT headwater.tools:443 "),
            "{asked:?}"
        );
        assert_eq!(ran.code, Some(1), "{}", ran.stdout);
        assert_eq!(ran.stdout, "");
        assert!(
            ran.stderr.contains("https://headwater.tools/releases.json"),
            "{}",
            ran.stderr
        );
    }
}

/// An empty value is not an absent flag: it is a path, it does not open, and
/// nothing is asked of the default location. So is a path that is absent.
#[test]
fn a_path_that_does_not_open_is_named_and_never_answered_from_the_default_location() {
    let root = scratch("no-index");
    let (proxy, requests) = serve(|_| Vec::new());
    for (path, named) in [
        ("absent.json", "`absent.json` does not open"),
        ("", "`` does not open"),
    ] {
        let ran = headwater_with(
            &root,
            &["releases", "--index", path],
            &[("HTTPS_PROXY", &proxy), ("ALL_PROXY", &proxy)],
        );
        assert_eq!(ran.code, Some(1), "{}", ran.stdout);
        assert_eq!(ran.stdout, "");
        assert!(ran.stderr.contains(named), "{}", ran.stderr);
    }
    assert!(requests.lock().expect("the record is whole").is_empty());
}

/// The verb reads no corpus and writes nothing: the directory it ran in holds
/// what it held before.
#[test]
fn the_verb_writes_nothing() {
    let root = scratch("writes-nothing");
    let index = engine_index(&root, PUBLISH_ORDER);
    let before = tree(&root);
    let ran = headwater(&root, &["releases", "--index", &index]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(tree(&root), before);
}
