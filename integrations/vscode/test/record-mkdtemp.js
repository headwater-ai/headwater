// SPDX-License-Identifier: Apache-2.0
//
// Preloaded by `scratch.test.js` through `NODE_OPTIONS=--require`: appends the
// path of every directory `fs.mkdtempSync` makes to the file that
// `HW_SCRATCH_RECORD` names, one per line. `scratch.test.js` reads it to prove
// that the suites made their scratch under the `TMPDIR` it counts, so an empty
// count is not empty because the scratch went somewhere else. It is not a
// suite, and nothing else loads it.

'use strict';

const fs = require('node:fs');

const record = process.env.HW_SCRATCH_RECORD;
if (record) {
  const mkdtempSync = fs.mkdtempSync;
  fs.mkdtempSync = (...args) => {
    const dir = mkdtempSync(...args);
    fs.appendFileSync(record, dir + '\n');
    return dir;
  };
}
