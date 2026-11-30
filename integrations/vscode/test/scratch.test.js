// SPDX-License-Identifier: Apache-2.0
//
// What holds the cleanup of `client.test.js` and `relay.test.js`: a run of
// either suite leaves nothing under the temporary directory, when its cases
// pass and when they fail (#2164). Each case runs the two suites in a child
// `node --test` with `TMPDIR` on an empty directory of its own, and counts what
// is left there once the child exits. The failing run preloads
// `test/fail-every-deepequal.js`, which makes every `assert.deepEqual` throw,
// so each case fails after it has made its scratch directory. Both runs also
// preload `test/record-mkdtemp.js`, which writes down every directory the
// suites made, outside the counted directory. Each case checks that list
// first: both suites made scratch, and all of it under the counted `TMPDIR`.
// Without that check, a child that never saw the `TMPDIR` would leave the
// count empty and pass. Run the suite with
// `node --test integrations/vscode/test/scratch.test.js`.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const SUITES = ['client.test.js', 'relay.test.js'].map((name) => path.join(__dirname, name));
const FAIL = path.join(__dirname, 'fail-every-deepequal.js');
const RECORD = path.join(__dirname, 'record-mkdtemp.js');

// Runs both suites with TMPDIR on a fresh directory. Answers the child's exit
// status, its count of failed cases, every directory the suites made, the
// TMPDIR they were given, and every entry they left behind there.
function runSuites(extraNodeOptions = '') {
  const outer = fs.mkdtempSync(path.join(os.tmpdir(), 'hw-vscode-scratch-'));
  try {
    const tmp = path.join(outer, 'tmp');
    const made = path.join(outer, 'made.txt');
    fs.mkdirSync(tmp);
    const env = { ...process.env, TMPDIR: tmp, HW_SCRATCH_RECORD: made };
    // The real-engine case skips with these unset, and it makes no scratch.
    delete env.HEADWATER_BIN;
    delete env.CI;
    // The parent runner passes its own test options down; the child starts clean.
    delete env.NODE_TEST_CONTEXT;
    env.NODE_OPTIONS = `${env.NODE_OPTIONS || ''} --require ${RECORD} ${extraNodeOptions}`.trim();
    const child = spawnSync(process.execPath, ['--test', ...SUITES], { env, encoding: 'utf8' });
    const failed = Number((/^# fail (\d+)$/m.exec(child.stdout) || [])[1]);
    const dirs = fs.existsSync(made) ? fs.readFileSync(made, 'utf8').trim().split('\n').filter(Boolean) : [];
    return { status: child.status, failed, dirs, tmp, left: fs.readdirSync(tmp), stdout: child.stdout };
  } finally {
    fs.rmSync(outer, { recursive: true, force: true });
  }
}

// The canary: both suites made scratch, and every directory they made is
// directly under the TMPDIR this file counts.
function assertMadeUnder(run) {
  const names = run.dirs.map((dir) => path.basename(dir));
  assert.ok(names.some((name) => name.startsWith('hw-vscode-')), `client.test.js made no scratch: ${run.dirs}`);
  assert.ok(names.some((name) => name.startsWith('hw-relay-')), `relay.test.js made no scratch: ${run.dirs}`);
  for (const dir of run.dirs) assert.equal(path.dirname(dir), run.tmp, `${dir} is not under the counted TMPDIR`);
}

test('a passing run of the client and relay suites leaves nothing under TMPDIR', () => {
  const run = runSuites();
  assert.equal(run.status, 0, `the suites failed:\n${run.stdout}`);
  assertMadeUnder(run);
  assert.deepEqual(run.left, []);
});

test('a run whose cases fail still leaves nothing under TMPDIR', () => {
  const run = runSuites(`--require ${FAIL}`);
  assert.notEqual(run.status, 0, 'the injected failure did not fail the suites');
  assert.ok(run.failed > 0, `no case failed:\n${run.stdout}`);
  assertMadeUnder(run);
  assert.deepEqual(run.left, []);
});
