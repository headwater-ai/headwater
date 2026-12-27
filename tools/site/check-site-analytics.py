#!/usr/bin/env python3
"""Open each hand-built page as a visitor does, and count the visits it reports.

WHAT THIS READS THAT NOTHING ELSE DOES

From 2026-09-06 to 2026-12-27 every hand-built page asked for a Google
Analytics tag, and the content policy in `site/_headers` refused it. The page
looked right, every check over this site was green, and no visit was counted.
`tools/site/check-site-console.py` and `tools/site/review-site.py` serve the
pages with no policy at all, so neither one can see that defect.

So this tool serves a page under the policies as they are committed, opens it
in a real browser as `https://headwater.tools/`, and asserts two things: no
policy refused anything, and the tag sent one visit. HW-DR-0205 is the record
that rules what the tag may do.

WHY NO VISIT REACHES GOOGLE

One TLS server on 127.0.0.1 answers for every host name, and the browser gets
`--host-resolver-rules=MAP * 127.0.0.1:<port>`. So it looks up no name and
opens no connection off this machine. The server records what the page would
have sent. A visit that this tool sent to the live property would be a false
one, and nobody could take it out again.

THE TAG THAT RUNS

By default the tag script is `STUB` below, a few lines that stand in for the
script Google serves. It reads `dataLayer` as that script does, and on a
`config` entry it sends one request to each place where the real one was seen
to send: the collect host, a regional collect host, and the two diagnostic
paths of the tag host. The two diagnostics are why the tag host is in
`img-src` and in `connect-src`: the real script sends one on about 1 load in
20, so a policy without them fails at random and not at once.

`--tag FILE` runs the real script from a copy on disk. A download of that
script is not a visit. Do not commit the copy: it is Google's, and it changes.

WHAT IT ASSERTS FOR EACH LOAD

  * The page answered 200, and its footer is in the page the browser built.
  * No content policy refused anything. Each policy gets a `report-uri`, which
    changes no enforcement, and the console is read as a second witness.
  * No script threw.
  * The page asked for the tag, and the tag sent one `page_view` with the
    identifier the page asked for. Under `--host` with another host name it
    sent none, and under `--tag-down` it could not.
  * The visit says that advertising storage is refused and analytics storage
    is granted (`gcs=G101`), and the next load brings the cookie back. With
    `--denied` it says that both are refused (`gcs=G100`), and no load ever
    brings a cookie.

USAGE

    python3 tools/site/check-site-analytics.py [SITE] [--chrome PATH]
        [--path PATH]... [--loads N] [--timeout S] [--tag FILE]
        [--region CC] [--denied] [--host NAME] [--tag-down]

SITE is a directory with a `_headers` file, `site` by default. A `--path` is a
served path such as `/glossary/`, and the default is every `index.html` under
SITE. `--loads` is how many times to open each one. `--region` is the country
the stub takes the visitor to be in, `US` by default. The real script carries
the region Google saw when it was downloaded, so `--region` does not move it.

WHAT IT WRITES

A certificate and one browser profile, in a temporary directory that goes at
the end. Where `HEADWATER_SCRATCH` names a directory, they go in a new
directory under it and stay there.

EXIT STATUS

    0  every load held
    1  at least one load did not
    2  an assumption is unmet: no page, no `_headers`, no `openssl`, an
       argument this tool does not know
    3  no browser to run, so nothing was checked. A caller must not read it as
       a pass, as for `check-site-console.py`.
"""

import glob
import http.server
import json
import os
import re
import shutil
import ssl
import subprocess
import sys
import tempfile
import threading
from pathlib import Path
from urllib.parse import parse_qsl, urlsplit

LIVE_HOST = "headwater.tools"
TAG_HOST = "www.googletagmanager.com"
COLLECT_DOMAIN = "google-analytics.com"
REPORT_PATH = "/__csp"
FOOTER_END = "<!-- headwater:footer end -->"

BROWSERS = (
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
)

# The headless shell that Playwright installs, as `review-site.py` looks for it.
PLAYWRIGHT_SHELL = os.path.expanduser(
    "~/.cache/ms-playwright/chromium_headless_shell-*/"
    "chrome-headless-shell-linux64/chrome-headless-shell"
)

# A consent entry with a `region` beats one without, whatever their order, and
# an unwritten answer reads `-`. Both are how the real script behaves.
STUB = """(function () {
  var id = new URL(document.currentScript.src).searchParams.get('id');
  var here = '%REGION%', everywhere = {}, regional = {};
  function answer(name) {
    var said = regional[name] || everywhere[name];
    return said === 'granted' ? '1' : said === 'denied' ? '0' : '-';
  }
  function read(entry) {
    if (entry[0] === 'consent' && entry[1] === 'default') {
      var regions = entry[2].region;
      if (regions && regions.indexOf(here) === -1) return;
      Object.assign(regions ? regional : everywhere, entry[2]);
    }
    if (entry[0] === 'config') {
      var gcs = 'G1' + answer('ad_storage') + answer('analytics_storage');
      if (answer('analytics_storage') !== '0') document.cookie = '_ga=GA1.1.1.1; path=/; max-age=63072000; secure';
      var query = '/g/collect?v=2&tid=' + entry[1] + '&gcs=' + gcs + '&en=';
      var post = {method: 'POST', mode: 'no-cors', keepalive: true};
      fetch('https://www.google-analytics.com' + query + 'page_view', post);
      fetch('https://region1.google-analytics.com' + query + 'user_engagement', post);
      new Image().src = 'https://www.googletagmanager.com/a?id=' + id;
      fetch('https://www.googletagmanager.com/td?id=' + id, {mode: 'no-cors'});
    }
  }
  var layer = window.dataLayer = window.dataLayer || [];
  layer.forEach(read);
  layer.push = function (entry) { read(entry); return Array.prototype.push.call(layer, entry); };
}());
"""


class Report(Exception):
    """An assumption this tool states, and stops on rather than reporting zero."""

    def __init__(self, lines, status=2):
        super().__init__(lines[0])
        self.lines = lines
        self.status = status


def read_rules(path):
    """The `_headers` file as (pattern, [(name, value)]), in the order written."""
    rules = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if not line[0].isspace():
            rules.append((line.strip(), []))
        elif rules and ":" in line:
            name, value = line.strip().split(":", 1)
            rules[-1][1].append((name.strip(), value.strip()))
    return rules


def headers_for(rules, path):
    """Every header each matching rule sets.

    Two rules that both set a content policy send two policies, and a browser
    enforces both. That is what the live site does, so it is what this serves.
    """
    found = []
    for pattern, headers in rules:
        if pattern == path or (pattern.endswith("*") and path.startswith(pattern[:-1])):
            found += headers
    return found


class Recorder:
    """What the server saw, in order. One load is read at a time."""

    def __init__(self, root, rules, host, tag):
        self.root = root
        self.rules = rules
        self.host = host
        self.tag = tag
        self.lock = threading.Lock()
        self.seen = []

    def note(self, **entry):
        with self.lock:
            self.seen.append(entry)

    def take(self):
        with self.lock:
            seen, self.seen = self.seen, []
        return seen


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    recorder = None

    def log_message(self, fmt, *args):
        return

    def answer(self, status, body=b"", headers=()):
        self.send_response(status)
        for name, value in headers:
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self.serve()

    def do_POST(self):
        self.serve()

    def do_OPTIONS(self):
        self.serve()

    def serve(self):
        host = (self.headers.get("Host") or "").split(":")[0]
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        url = urlsplit(self.path)
        recorder = self.recorder
        if host == recorder.host:
            if url.path == REPORT_PATH:
                said = json.loads(body.decode("utf-8", "replace")).get("csp-report", {})
                recorder.note(
                    kind="refused",
                    directive=said.get("violated-directive"),
                    what=said.get("blocked-uri"),
                )
                return self.answer(204)
            return self.page(url.path)
        if host == TAG_HOST and url.path == "/gtag/js":
            recorder.note(kind="tag", id=dict(parse_qsl(url.query)).get("id"))
            return self.answer(200, recorder.tag, [("Content-Type", "application/javascript")])
        if host == TAG_HOST:
            recorder.note(kind="diagnostic", path=url.path)
        elif host == COLLECT_DOMAIN or host.endswith("." + COLLECT_DOMAIN):
            # The real script can put more than one event in a body, one line
            # each, beside the fields that the query holds for all of them.
            shared = dict(parse_qsl(url.query))
            lines = [dict(parse_qsl(line)) for line in body.decode("utf-8", "replace").splitlines()]
            for event in [line for line in lines if "en" in line] or [{}]:
                recorder.note(kind="event", host=host, fields={**shared, **event})
        elif recorder.host in (self.headers.get("Referer") or "") + (self.headers.get("Origin") or ""):
            # Without a page's name on it, a request is the browser's own.
            recorder.note(kind="stranger", host=host, path=url.path)
        return self.answer(204, b"", [("Access-Control-Allow-Origin", "*")])

    def page(self, path):
        recorder = self.recorder
        file = recorder.root / path.lstrip("/") / "index.html"
        if not path.endswith("/") or not file.is_file():
            return self.answer(404)
        headers = [("Content-Type", "text/html; charset=utf-8")]
        for name, value in headers_for(recorder.rules, path):
            # This certificate is nobody's, and a browser that was told to
            # insist on a good one would refuse the next load.
            if name.lower() == "strict-transport-security":
                continue
            if name.lower() == "content-security-policy":
                value += "; report-uri " + REPORT_PATH
            headers.append((name, value))
        recorder.note(kind="page", path=path, cookie=self.headers.get("Cookie") or "")
        return self.answer(200, file.read_bytes(), headers)


class Server(http.server.ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True
    request_queue_size = 256

    def handle_error(self, request, client_address):
        # The browser closes a socket the moment it has what it needs.
        return


def certificate(work):
    cert, key = work / "cert.pem", work / "key.pem"
    if not shutil.which("openssl"):
        raise Report(["no `openssl` on this host, and this tool needs a certificate to serve a page over TLS."])
    subprocess.run(
        ["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2"]
        + ["-subj", "/CN=" + LIVE_HOST, "-keyout", str(key), "-out", str(cert)],
        check=True,
        capture_output=True,
    )
    return cert, key


def serve(recorder, work):
    Handler.recorder = recorder
    server = Server(("127.0.0.1", 0), Handler)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(*certificate(work))
    # The handshake happens in the thread of its own connection, so a browser
    # that opens a socket and says nothing on it holds up no other one.
    server.socket = context.wrap_socket(server.socket, server_side=True, do_handshake_on_connect=False)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def browser_argv(browser, profile, host, port, tag_down):
    rules = "MAP * 127.0.0.1:%d" % port
    if tag_down:
        rules = "MAP %s 127.0.0.1:%d, MAP * ~NOTFOUND" % (host, port)
    return [
        browser,
        "--headless=new",
        "--disable-gpu",
        "--no-sandbox",
        "--disable-dev-shm-usage",
        "--ignore-certificate-errors",
        "--host-resolver-rules=" + rules,
        "--enable-logging=stderr",
        "--v=0",
        "--virtual-time-budget=8000",
        "--window-size=1280,800",
        "--user-data-dir=" + str(profile),
        "--dump-dom",
    ]


def judge(seen, result, options, stored):
    """What is wrong with one load. `stored`: the load before it sent a visit."""
    wrong = []
    kinds = {}
    for entry in seen:
        kinds.setdefault(entry["kind"], []).append(entry)
    dom = result.stdout.decode("utf-8", "replace")
    console = [line for line in result.stderr.decode("utf-8", "replace").splitlines() if ":CONSOLE:" in line]

    if result.returncode != 0:
        wrong.append("the browser exited %d" % result.returncode)
    if not kinds.get("page"):
        wrong.append("the browser never asked for the page, or no page is there")
    if FOOTER_END not in dom:
        wrong.append("the page the browser built has no footer, so it did not load to the end")
    for entry in kinds.get("refused", []):
        wrong.append("a content policy refused %s, under `%s`" % (entry["what"], entry["directive"]))
    if not kinds.get("refused"):
        for line in console:
            if "Content Security Policy" in line:
                wrong.append("the console says a content policy refused something: " + line.strip())
    for line in console:
        if "Uncaught" in line:
            wrong.append("a script threw: " + line.strip())
    for entry in kinds.get("stranger", []):
        wrong.append("the page reached %s%s" % (entry["host"], entry["path"]))

    visits = [e["fields"] for e in kinds.get("event", []) if e["fields"].get("en") == "page_view"]
    cookies = "".join(e["cookie"] for e in kinds.get("page", []))
    if options["tag_down"]:
        return wrong
    asked = kinds.get("tag", [])
    # Not "once": on about 1 load in 100 the real script sends a diagnostic to
    # its own address, and it still sends one visit.
    if not asked:
        wrong.append("the page never asked for the tag")
    if options["host"] != LIVE_HOST:
        if kinds.get("event"):
            wrong.append("%d events left a page served as %s, which is not the live site" % (len(kinds["event"]), options["host"]))
        return wrong
    if len(visits) != 1:
        wrong.append("the tag sent %d visits, not one" % len(visits))
    want = "G100" if options["denied"] else "G101"
    for visit in visits:
        if asked and visit.get("tid") != asked[0]["id"]:
            wrong.append("the visit went to %s, and the page asked for the tag of %s" % (visit.get("tid"), asked[0]["id"]))
        if visit.get("gcs") != want:
            wrong.append("the visit says gcs=%s, not %s" % (visit.get("gcs"), want))
    if options["denied"] and "_ga" in cookies:
        wrong.append("a cookie came back from a visitor who must get none: " + cookies)
    if not options["denied"] and stored and "_ga=" not in cookies:
        wrong.append("the cookie of the load before did not come back")
    return wrong


def parse(argv):
    options = {
        "root": None,
        "chrome": os.environ.get("HEADWATER_CHROME") or None,
        "paths": [],
        "loads": 1,
        "timeout": 90,
        "tag": None,
        "region": "US",
        "denied": False,
        "host": LIVE_HOST,
        "tag_down": False,
    }
    valued = {
        "--chrome": "chrome",
        "--loads": "loads",
        "--timeout": "timeout",
        "--tag": "tag",
        "--region": "region",
        "--host": "host",
    }
    rest = list(argv)
    while rest:
        item = rest.pop(0)
        if item in valued or item == "--path":
            if not rest:
                raise Report(["`%s` names no value." % item])
            value = rest.pop(0)
            if item == "--path":
                options["paths"].append(value)
            elif item in ("--loads", "--timeout"):
                if not value.isdigit() or int(value) < 1:
                    raise Report(["`%s %s` is not a positive whole number." % (item, value)])
                options[valued[item]] = int(value)
            else:
                options[valued[item]] = value
        elif item == "--denied":
            options["denied"] = True
        elif item == "--tag-down":
            options["tag_down"] = True
        elif item.startswith("--"):
            raise Report(["unknown argument `%s`. The header of this file has the usage." % item])
        elif options["root"] is None:
            options["root"] = Path(item)
        else:
            raise Report(["more than one directory named: `%s` and `%s`." % (options["root"], item)])
    options["root"] = options["root"] or Path("site")
    return options


def resolve_browser(named):
    if named:
        found = shutil.which(named) or (named if os.path.isfile(named) else None)
        if found:
            return found
        raise Report(["no browser at `%s`, which `--chrome` or `HEADWATER_CHROME` named." % named], status=3)
    for candidate in BROWSERS:
        found = shutil.which(candidate)
        if found:
            return found
    shells = sorted(glob.glob(PLAYWRIGHT_SHELL))
    if shells:
        return shells[-1]
    raise Report(
        [
            "SKIPPED: no browser on this host, so no page was opened and this run checked nothing.",
            "  Name one with `--chrome PATH` or `HEADWATER_CHROME`.",
        ],
        status=3,
    )


def collect(root):
    pages = []
    for file in sorted(root.rglob("index.html")):
        folder = file.parent.relative_to(root).as_posix()
        pages.append("/" if folder == "." else "/%s/" % folder)
    if not pages:
        raise Report(["no `index.html` under `%s`, so this run checked nothing." % root])
    return pages


def check(options, browser, work):
    root = options["root"]
    headers = root / "_headers"
    if not headers.is_file():
        raise Report(["no `_headers` in `%s`, so there is no content policy to serve a page under." % root])
    pages = options["paths"] or collect(root)
    if options["tag"]:
        tag = Path(options["tag"]).read_bytes()
    else:
        tag = STUB.replace("%REGION%", options["region"]).encode("utf-8")
    recorder = Recorder(root, read_rules(headers), options["host"], tag)
    server = serve(recorder, work)
    argv = browser_argv(browser, work / "profile", options["host"], server.server_address[1], options["tag_down"])

    failed = visits = refused = diagnostics = loads = sent = 0
    for path in pages:
        for _ in range(options["loads"]):
            recorder.take()
            try:
                result = subprocess.run(
                    argv + ["https://%s%s" % (options["host"], path)],
                    capture_output=True,
                    timeout=options["timeout"],
                    check=False,
                )
                seen = recorder.take()
                wrong = judge(seen, result, options, stored=sent > 0)
            except subprocess.TimeoutExpired:
                seen = recorder.take()
                wrong = ["the browser did not finish in %ds" % options["timeout"]]
            loads += 1
            sent = sum(1 for e in seen if e["kind"] == "event" and e["fields"].get("en") == "page_view")
            visits += sent
            refused += sum(1 for e in seen if e["kind"] == "refused")
            diagnostics += sum(1 for e in seen if e["kind"] == "diagnostic")
            failed += bool(wrong)
            for line in wrong:
                print("%s: %s" % (path, line))
    server.shutdown()
    server.server_close()
    print(
        "%d of %d loads failed, over %d page%s as %s: %d visits, %d refusals by a content policy, %d diagnostics"
        % (failed, loads, len(pages), "" if len(pages) == 1 else "s", options["host"], visits, refused, diagnostics)
    )
    return 1 if failed else 0


def main(argv):
    try:
        options = parse(argv)
        browser = resolve_browser(options["chrome"])
        kept = os.environ.get("HEADWATER_SCRATCH")
        if kept:
            return check(options, browser, Path(tempfile.mkdtemp(dir=kept, prefix="analytics-")))
        with tempfile.TemporaryDirectory(prefix="headwater-analytics-", ignore_cleanup_errors=True) as work:
            return check(options, browser, Path(work))
    except Report as report:
        for line in report.lines:
            print(line, file=sys.stderr)
        return report.status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
