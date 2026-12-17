// SPDX-License-Identifier: Apache-2.0
//
// What holds `integrations/vscode/client.js`, which makes every decision about
// what the engine answered. `extension.js` is glue over the `vscode` module,
// which `node --test` cannot load, so no test here runs it. It still decides
// four things that nothing holds, and `README.md` under *Tests* names them.
//
// The first test runs against the real engine: `HEADWATER_BIN` names it. With
// the variable unset it skips with a printed reason on a workstation, and it
// fails in CI, where a skip would hide the one case that reads a real corpus.
//
// Every other test drives `test/fake-server.js`, which replays a session that
// the real server recorded under `test/fixtures/` and writes down what it was
// asked. Run the suite with `node --test integrations/vscode/test/client.test.js`.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const client = require('../client.js');

const REPO = path.resolve(__dirname, '..', '..', '..');
const FAKE = path.join(__dirname, 'fake-server.js');
const FIXTURES = path.join(__dirname, 'fixtures');

// What `route` answers on every failure: no pointers, nothing withheld, no silence.
const EMPTY = { pointers: [], withheld: 0, silence: null };

// Every scratch directory a case makes, under the temporary directory, which
// `TMPDIR` moves. The `after` hook removes them all once the last case has
// run, and it runs when a case fails too, so a run leaves none behind (#2164).
const scratch = [];
function scratchDir(prefix) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  scratch.push(dir);
  return dir;
}
test.after(() => {
  for (const dir of scratch) fs.rmSync(dir, { recursive: true, force: true });
});

// A client aimed at the fake server: `node fake-server.js mcp --root <root>`.
function fake(fixture, extra = {}) {
  const record = path.join(scratchDir('hw-vscode-'), 'record.jsonl');
  const options = {
    root: REPO,
    bin: process.execPath,
    binArgs: [FAKE],
    env: { ...process.env, FAKE_FIXTURE: path.join(FIXTURES, fixture), FAKE_RECORD: record },
    ...extra,
  };
  const asked = () =>
    fs.existsSync(record)
      ? fs.readFileSync(record, 'utf8').trim().split('\n').map((line) => JSON.parse(line))
      : [];
  return { options, asked };
}

// The live case gives each engine session 30 s, not the 5 s the client
// defaults to: each query is a cold start that walks the corpus, about 2.0 s of
// CPU, and 6.4 s of wall time was measured on a loaded host (#2479). The cases
// over the fake server hold the give-up when the engine is past its budget.
const LIVE_TIMEOUT_MS = 30000;

test('governing answers the contract\'s pointers, silence for an ungoverned path, and nothing when the server is unreachable', async (t) => {
  const bin = process.env.HEADWATER_BIN;
  if (!bin) {
    if (process.env.CI) {
      assert.fail('HEADWATER_BIN is unset in CI; this case must run against the built engine');
    }
    t.skip('HEADWATER_BIN is unset: build the engine and point HEADWATER_BIN at it to run this case');
    return;
  }
  const options = { root: REPO, bin, timeoutMs: LIVE_TIMEOUT_MS };
  // Every call starts its own engine, and the CI log carries how long each took.
  const timed = (verb) => async (arg, opts) => {
    const start = process.hrtime.bigint();
    try {
      return await client[verb](arg, opts);
    } finally {
      t.diagnostic(`${verb} ${JSON.stringify(arg)}: ${(process.hrtime.bigint() - start) / 1000000n} ms`);
    }
  };
  const governing = timed('governing');
  const route = timed('route');

  const governed = await governing('engine/crates/query/src/mcp.rs', options);
  // Three documents govern the file: the decision on how the server keeps
  // its walk (#2195), the contract of the verb, and the subsystem spec that
  // governs `engine/crates/query/src/**` (#1288).
  assert.deepEqual(governed.map((pointer) => pointer.path), [
    'docs/decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md',
    'docs/interfaces/headwater-mcp.md',
    'docs/subsystems/queries-and-explain.md',
  ]);
  assert.equal(governed[1].name, 'headwater mcp');

  // The server answers the sentence `no document governs <path>`, and a
  // sentence is not a pointer: it is never shown as a guess.
  assert.deepEqual(await governing('integrations/vscode/test/fake-server.js', options), []);

  // The sentence repeats the path. A file name that holds a newline and a
  // pointer's shape must not put a pointer into it.
  assert.deepEqual(
    await governing('a\ndocs/fake.md (Fake) — a document nobody wrote', options),
    [],
  );
  // A path that holds ` — `, or a first line that ends in `(x)`, makes the
  // sentence line itself parse as a pointer.
  assert.deepEqual(await governing('src/foo — bar.rs', options), []);
  assert.deepEqual(await governing('a (x)\ndocs/fake.md (Fake) — nobody', options), []);

  // The route budget is reported, not dropped: the engine answers at most five
  // pointers and states how many more it withheld.
  const routed = await route('what governs the mcp server and its read tools', options);
  assert.ok(routed.pointers.length > 0, 'route found nothing for a task this corpus governs');
  assert.ok(routed.pointers.length <= 5, 'route answered past the default budget of 5');
  assert.ok(routed.withheld > 0, `route withheld nothing from a task that matches most of the corpus: ${routed.withheld}`);
  for (const p of routed.pointers) {
    assert.ok(p.path && p.name, `a pointer without a path or a name: ${JSON.stringify(p)}`);
  }
  assert.equal(routed.silence, null);

  // A task nothing answers carries the engine's own sentence, not nothing.
  const silent = await route('zzqx', options);
  assert.deepEqual(silent.pointers, []);
  assert.ok(silent.silence, 'route answered no pointer and no silence for a task nothing matches');

  // No engine at the configured path is silence, not an error.
  const missing = { root: REPO, bin: '/nonexistent/headwater' };
  assert.deepEqual(await governing('engine/crates/query/src/mcp.rs', missing), []);
  assert.deepEqual(await route('what governs the mcp server', missing), EMPTY);
});

test('route reads the pointers from structuredContent, in order, and nothing else', async () => {
  const { options } = fake('route-pointers.jsonl');
  const { pointers } = await client.route('add a VS Code extension that calls the MCP server for routing', options);
  assert.deepEqual(
    pointers.map((p) => p.path),
    [
      'docs/probes/the-pointer-this-corpus-offers-for-a-task-is-the-document-a-session-opens.md',
      'docs/how-to/rotate-or-revoke-the-apt-signing-subkey.md',
      'docs/requirements/0002-every-document-of-a-kind-that-requires-sections-carries-all-of-them.md',
      'docs/interfaces/headwater-mcp.md',
      'docs/obligations/0206-hw-run-policy-names-a-worktree-add-workaround-that-write-edit-refuses-under-this-harness.md',
    ],
  );
  const mcp = pointers[3];
  assert.equal(mcp.name, 'headwater mcp');
  assert.equal(mcp.asserted, null);
  assert.equal(
    mcp.summary,
    'How the stdio MCP server exposes read tools, optional working-tree writes, and a one-write session seal.',
  );
});

const ENGINE_LINE =
  'headwater: this corpus asks for engine ">=9" in .headwater/taxonomy.yml, and this is engine 0.8.1';

test('the engine\'s line about an engine outside the corpus range reaches onEngine once, and the pointers do not move', async () => {
  const plain = fake('route-pointers.jsonl');
  const expected = await client.route('add a VS Code extension', plain.options);
  assert.ok(expected.pointers.length > 0, 'the fixture answers pointers');

  const heard = [];
  const { options } = fake('route-pointers.jsonl');
  options.env = { ...options.env, FAKE_STDERR: ENGINE_LINE };
  options.onEngine = (line) => heard.push(line);
  assert.deepEqual(await client.route('add a VS Code extension', options), expected);
  assert.deepEqual(heard, [ENGINE_LINE]);

  // Any other line on standard error is not passed on.
  const other = [];
  const quiet = fake('route-pointers.jsonl');
  quiet.options.env = { ...quiet.options.env, FAKE_STDERR: 'headwater: something else went to the log' };
  quiet.options.onEngine = (line) => other.push(line);
  assert.deepEqual(await client.route('add a VS Code extension', quiet.options), expected);
  assert.deepEqual(other, []);

  // A callback that throws does not cost the answer.
  const loud = fake('route-pointers.jsonl');
  loud.options.env = { ...loud.options.env, FAKE_STDERR: ENGINE_LINE };
  loud.options.onEngine = () => {
    throw new Error('the log is gone');
  };
  assert.deepEqual(await client.route('add a VS Code extension', loud.options), expected);
});

test('route reports the count the budget withheld, and governing withholds nothing', async () => {
  const withheld = await client.route('x', fake('route-pointers.jsonl').options);
  assert.equal(withheld.pointers.length, 5);
  assert.equal(withheld.withheld, 196);
  assert.equal((await client.route('x', fake('route-paren-path.jsonl').options)).withheld, 0);
  // `governing_docs_for_path` has no budget, so it answers the pointers alone.
  assert.ok(Array.isArray(await client.governing('src/my module.rs', fake('governing-spaced-path.jsonl').options)));
  // What the extension shows beside the list: a count above zero, and nothing at zero.
  assert.equal(client.withheldNote(withheld), '196 more withheld by the budget');
  assert.equal(client.withheldNote({ pointers: withheld.pointers, withheld: 1 }), '1 more withheld by the budget');
  assert.equal(client.withheldNote({ pointers: withheld.pointers, withheld: 0 }), null);
});

test('a path that holds " (", a name with spaces and a summary past 80 columns read back exactly', async () => {
  // The text form split this path at its first ` (`, and a fold of this
  // summary at 80 columns starts a line with `governs`, which the text reader
  // took for evidence (#1248).
  const { options } = fake('route-paren-path.jsonl');
  assert.deepEqual(await client.route('why is quarantine throttling one quota rule', options), {
    pointers: [
      {
        path: 'docs/decisions/a (draft) note.md',
        name: 'Quota notes at the edge',
        summary: 'why the quota governs each retry of a tenant, and what quarantine throttling does at the edge',
        asserted: 'nobody accepted this document',
      },
    ],
    withheld: 0,
    silence: null,
  });
});

test('an answer with pointers in its text and no structuredContent is no pointers', async () => {
  // Recorded from an engine older than #1248. The text is never parsed.
  const { options } = fake('route-text-only.jsonl');
  assert.deepEqual(await client.route('add a VS Code extension that calls the MCP server for routing', options), EMPTY);
});

test('an [asserted: ...] pointer keeps its warrant', async () => {
  const { options } = fake('route-pointers.jsonl');
  const { pointers: [first] } = await client.route('anything', options);
  assert.equal(first.asserted, 'nobody accepted this document');
  assert.ok(!first.summary.includes('[asserted'));
});

test('the no-purpose-matched answer is no pointers, with the engine\'s sentence', async () => {
  const { options } = fake('route-no-purpose.jsonl');
  assert.deepEqual(await client.route('zzqx', options), {
    pointers: [],
    withheld: 0,
    silence: 'no declared purpose answers this task',
  });
});

test('isError: true is no pointers', async () => {
  const { options } = fake('is-error.jsonl');
  assert.deepEqual(await client.governing('a/b.rs', options), []);
});

test('isError: true is no pointers even when the answer carries structuredContent pointers', async () => {
  // `route-paren-path.jsonl` with `isError` set, so the flag alone decides.
  const { options } = fake('is-error-with-pointers.jsonl');
  assert.deepEqual(await client.route('why is quarantine throttling one quota rule', options), EMPTY);
});

test('output past one megabyte is no pointers, and output below it is read', async () => {
  const flooded = (bytes) => {
    const { options } = fake('route-paren-path.jsonl');
    return { ...options, env: { ...options.env, FAKE_FLOOD: String(bytes) } };
  };
  assert.deepEqual(await client.route('x', flooded(2000000)), EMPTY);
  assert.equal((await client.route('x', flooded(500000))).pointers.length, 1);
});

test('garbage on stdout is no pointers', async () => {
  const { options } = fake('garbage.jsonl');
  assert.deepEqual(await client.governing('a/b.rs', options), []);
});

test('a JSON-RPC error answer is no pointers', async () => {
  const { options } = fake('rpc-error.jsonl');
  assert.deepEqual(await client.route('x', options), EMPTY);
});

test('a server that exits non-zero is no pointers, even after an answer', async () => {
  const { options } = fake('route-pointers.jsonl', {
    env: { ...fake('route-pointers.jsonl').options.env, FAKE_EXIT: '3' },
  });
  assert.deepEqual(await client.route('x', options), EMPTY);
});

// Its own bound, below the fake server's ten seconds: a client whose timeout
// does not fire fails here rather than hanging the suite.
test('a server that never answers is no pointers within the timeout', { timeout: 3000 }, async () => {
  const { options } = fake('silent', { timeoutMs: 300 });
  const started = Date.now();
  assert.deepEqual(await client.governing('a/b.rs', options), []);
  assert.ok(Date.now() - started < 3000, 'the client waited past its timeout');
});

// `governing` drops the withheld count and the silence, so the case above
// cannot see a timeout that answers a nonzero count. `route` returns both.
test('a route over a server that never answers is the empty answer within the timeout', { timeout: 3000 }, async () => {
  const { options } = fake('silent', { timeoutMs: 300 });
  const started = Date.now();
  assert.deepEqual(await client.route('x', options), EMPTY);
  assert.ok(Date.now() - started < 3000, 'the client waited past its timeout');
});

test('a workspace with no .headwater/ spawns nothing and answers nothing', async () => {
  const empty = scratchDir('hw-vscode-empty-');
  const { options, asked } = fake('route-pointers.jsonl', { root: empty });
  assert.deepEqual(await client.route('x', options), EMPTY);
  assert.deepEqual(asked(), []);
});

test('the client speaks only the query class: initialize, initialized, and an allowlisted tool, never --write', async () => {
  const { options, asked } = fake('route-pointers.jsonl');
  await client.route('what governs this', options);
  await client.governing('engine/crates/query/src/mcp.rs', options);
  const records = asked();
  const argvs = records.filter((r) => r.argv).map((r) => r.argv);
  assert.equal(argvs.length, 2, 'one session per query');
  for (const argv of argvs) {
    assert.deepEqual(argv, ['mcp', '--root', REPO]);
    assert.ok(!argv.includes('--write'));
  }
  const messages = records.filter((r) => r.message).map((r) => r.message);
  assert.deepEqual(
    messages.map((m) => m.method),
    ['initialize', 'notifications/initialized', 'tools/call', 'initialize', 'notifications/initialized', 'tools/call'],
  );
  const calls = messages.filter((m) => m.method === 'tools/call').map((m) => m.params);
  assert.deepEqual(calls, [
    { name: 'route', arguments: { task: 'what governs this' } },
    { name: 'governing_docs_for_path', arguments: { path: 'engine/crates/query/src/mcp.rs' } },
  ]);
  assert.deepEqual([...client.TOOLS], ['route', 'governing_docs_for_path']);
  assert.ok(Object.isFrozen(client.TOOLS));
});

test('asking for any tool outside the allowlist throws before anything spawns', () => {
  const { options, asked } = fake('route-pointers.jsonl');
  for (const tool of ['new', 'fix', 'check', 'explain', 'related', 'resolve_identifier', '']) {
    assert.throws(() => client.ask(tool, { path: 'x' }, options), /not a tool this client calls/);
  }
  assert.deepEqual(asked(), []);
});

test('readPointers takes each element of structuredContent.pointers, and nothing else', () => {
  assert.deepEqual(
    client.readPointers({
      pointers: [
        { path: 'docs/a (b).md', kind: 'decision', name: 'A (b) c', summary: 'sum — more', unwarranted: false },
        { path: 'docs/a.md', kind: 'decision', summary: 'only a summary', unwarranted: true },
      ],
    }),
    [
      { path: 'docs/a (b).md', name: 'A (b) c', summary: 'sum — more', asserted: null },
      { path: 'docs/a.md', name: null, summary: 'only a summary', asserted: 'nobody accepted this document' },
    ],
  );
  assert.deepEqual(client.readPointers({ pointers: [] }), []);
  assert.deepEqual(client.readPointers(undefined), []);
  assert.deepEqual(client.readPointers({}), []);
  assert.deepEqual(client.readPointers({ pointers: 'docs/a.md' }), []);
  // One element that is not a pointer makes the whole answer untrusted.
  assert.deepEqual(client.readPointers({ pointers: [{ path: 'docs/a.md' }, { name: 'no path' }] }), []);
});

test('readAnswer takes withheld only when it is a non-negative safe integer', () => {
  const pointers = [{ path: 'docs/a.md', summary: 's' }];
  assert.deepEqual(client.readAnswer({ pointers, withheld: 7 }).withheld, 7);
  assert.deepEqual(client.readAnswer({ pointers, withheld: 0 }).withheld, 0);
  for (const bad of [-1, 1.5, '3', null, Number.MAX_SAFE_INTEGER + 1, Infinity, NaN]) {
    assert.equal(client.readAnswer({ pointers, withheld: bad }).withheld, 0, `withheld ${String(bad)}`);
  }
  assert.deepEqual(client.readAnswer({ pointers }).withheld, 0);
  assert.deepEqual(client.readAnswer(undefined), EMPTY);
  // An empty list is a heard answer, and its count stands.
  assert.deepEqual(client.readAnswer({ pointers: [], withheld: 9 }), { pointers: [], withheld: 9, silence: null });
});

test('readAnswer takes the silence only from an answer with no pointer, and only as a non-empty string', () => {
  const silence = { reason: 'no_purpose_matched', says: 'no declared purpose answers this task' };
  assert.equal(client.readAnswer({ pointers: [], withheld: 0, silence }).silence, silence.says);
  // A silence beside pointers is not shown: the pointers are the answer.
  assert.equal(client.readAnswer({ pointers: [{ path: 'docs/a.md' }], silence }).silence, null);
  for (const bad of [undefined, null, 'says', {}, { says: '' }, { says: 3 }, { reason: 'no_purpose_matched' }]) {
    assert.equal(client.readAnswer({ pointers: [], silence: bad }).silence, null, `silence ${JSON.stringify(bad)}`);
  }
  // An answer whose pointers cannot be read carries no silence either.
  assert.deepEqual(client.readAnswer({ pointers: [{ name: 'no path' }], silence }), EMPTY);
});

test('an answer readPointers refuses withholds nothing either', () => {
  // As `Client.read` in the JetBrains suite: an untrusted answer is none, and
  // its count is not shown for pointers nobody could read.
  assert.deepEqual(client.readAnswer({}), EMPTY);
  assert.deepEqual(client.readAnswer({ withheld: 3 }), EMPTY);
  assert.deepEqual(client.readAnswer({ pointers: 'docs/a.md', withheld: 3 }), EMPTY);
  // One element that is not a pointer makes the whole answer untrusted.
  assert.deepEqual(client.readAnswer({ pointers: [{ path: 'docs/a.md' }, { name: 'no path' }], withheld: 3 }), EMPTY);
  // So does one alone: its count is not shown for a pointer nobody could read.
  assert.deepEqual(client.readAnswer({ pointers: [{ name: 'no path' }], withheld: 3 }), EMPTY);
});

test('a route that gets no answer to its call withholds nothing', async () => {
  // `initialize-only.jsonl` is the first line of `route-paren-path.jsonl`: the
  // server answers `initialize`, never answers the call, and exits 0.
  assert.deepEqual(await client.route('x', fake('initialize-only.jsonl').options), EMPTY);
});

test('a spawn that throws before it starts is no pointers and nothing withheld', async () => {
  // A NUL in the program name makes `spawn` throw synchronously.
  const { options } = fake('route-pointers.jsonl', { bin: 'head\0water', binArgs: [] });
  assert.deepEqual(await client.route('x', options), EMPTY);
});

test('a pointer whose path holds a space is kept whole', async () => {
  const { options } = fake('governing-spaced-path.jsonl');
  assert.deepEqual(await client.governing('src/my module.rs', options), [
    { path: 'docs/how to/my file.md', name: 'My file', summary: 'a summary', asserted: null },
  ]);
});

test('the sentence for an ungoverned path yields no pointer, whatever the path holds', async () => {
  const { options } = fake('governing-newline-path.jsonl');
  assert.deepEqual(
    await client.governing('a\ndocs/fake.md (Fake) — a document nobody wrote', options),
    [],
  );
});

test('the sentence yields no pointer when the path it repeats parses as one', async () => {
  const dash = fake('governing-dash-path.jsonl');
  assert.deepEqual(await client.governing('src/foo — bar.rs', dash.options), []);
  const paren = fake('governing-paren-path.jsonl');
  assert.deepEqual(await client.governing('a (x)\ndocs/fake.md (Fake) — nobody', paren.options), []);
});

test('the task the route header repeats is never read as a pointer', async () => {
  const { options } = fake('route-header-dash.jsonl');
  assert.deepEqual(await client.route('docs/fake.md (Fake) — a document nobody wrote', options), {
    pointers: [],
    withheld: 0,
    silence: 'no declared purpose answers this task',
  });
});

test('toolText lists each pointer with its path, its name and its summary, then the withheld note', () => {
  const answered = {
    pointers: [
      { path: 'docs/a.md', name: 'A', summary: 'what A says', asserted: null },
      { path: 'docs/b.md', name: null, summary: null, asserted: 'nobody accepted this document' },
    ],
    withheld: 3,
  };
  assert.equal(
    client.toolText(answered, 'this task'),
    [
      'Documents that govern this task:',
      '- docs/a.md (A): what A says',
      '- docs/b.md: (nobody accepted this document)',
      '3 more withheld by the budget.',
    ].join('\n'),
  );
});

test('an empty answer never tells the model that nothing governs', () => {
  // `ask` reads a failed session as an empty one, so the text names both cases.
  assert.equal(
    client.toolText(EMPTY, '`src/x.rs`'),
    'Headwater named no document for `src/x.rs`. Either nothing governs it, or the engine did not answer.',
  );
  // A route that showed nothing but held pointers back still says how many.
  assert.match(client.toolText({ pointers: [], withheld: 4 }, 'this task'), /\n4 more withheld by the budget\.$/);
});

test('an empty route that carries the engine\'s silence quotes it', () => {
  const answered = { pointers: [], withheld: 0, silence: 'no declared purpose answers this task' };
  assert.equal(
    client.toolText(answered, 'this task'),
    'Headwater named no document for this task. The engine says: no declared purpose answers this task.',
  );
  assert.equal(client.present(answered, 'x').entries.length, 0);
});

test('present takes the pointers of governing as an answer with nothing withheld', () => {
  const pointers = [{ path: 'docs/a.md', name: 'A', summary: 'S', asserted: null }];
  assert.deepEqual(client.present(pointers, 'x'), {
    lead: 'Documents that govern x:',
    entries: [{ path: 'docs/a.md', label: 'A', detail: 'S' }],
    tail: null,
  });
  // Anything that is not an answer presents as the empty one.
  assert.deepEqual(client.present(undefined, 'x').entries, []);
  assert.deepEqual(client.present({ pointers: 'no' }, 'x').entries, []);
});

test('resolveBin finds a binary on PATH or at a path, and nothing otherwise', () => {
  const dir = scratchDir('hw-vscode-bin-');
  const bin = path.join(dir, 'headwater');
  fs.writeFileSync(bin, '');
  assert.equal(client.resolveBin('headwater', { PATH: `/nonexistent:${dir}` }, 'linux'), bin);
  assert.equal(client.resolveBin(bin, {}, 'linux'), bin);
  assert.equal(client.resolveBin('headwater', { PATH: '/nonexistent' }, 'linux'), null);
  assert.equal(client.resolveBin(path.join(dir, 'missing'), {}, 'linux'), null);
  // A directory is not the binary.
  assert.equal(client.resolveBin(dir, {}, 'linux'), null);
  assert.equal(client.resolveBin('', { PATH: dir }, 'linux'), null);
  // On Windows a bare name is tried with each PATHEXT extension.
  fs.writeFileSync(path.join(dir, 'hw.EXE'), '');
  assert.equal(client.resolveBin('hw', { PATH: dir, PATHEXT: '.EXE' }, 'win32'), path.join(dir, 'hw.EXE'));
});
