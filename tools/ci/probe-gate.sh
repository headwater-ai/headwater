#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Stub: diffs the head commit alone, which the fixtures must refuse.
if [ "$EVENT" != push ]; then echo "run=true" >> "$GITHUB_OUTPUT"; exit 0; fi
if git diff --name-only HEAD~1 HEAD | grep -q -e '^tools/probe/' -e '^\.headwater/probe\.yml$' -e '^\.github/workflows/ci\.yml$'; then
  echo "run=true" >> "$GITHUB_OUTPUT"
else
  echo "probe-gate: no probe path changed"
  echo "run=false" >> "$GITHUB_OUTPUT"
fi
