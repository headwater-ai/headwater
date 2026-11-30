// SPDX-License-Identifier: Apache-2.0
//
// Preloaded by `scratch.test.js` through `NODE_OPTIONS=--require`: makes every
// `assert.deepEqual` throw, so each case that calls it fails after it has made
// its scratch directory. It is not a suite, and nothing else loads it.

'use strict';

const strict = require('node:assert/strict');

strict.deepEqual = () => {
  throw new Error('injected failure: scratch.test.js checks that a failing case leaves no scratch');
};
