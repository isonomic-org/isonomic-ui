#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Install the harness's dependencies. qa/ci/reference.sh runs this from the
# harness folder and treats a non-zero exit as "harness missing", so parity is
# skipped rather than compared against something that is not the original.
#
# The originals are built from their public source by the private part of the
# harness: package.json (the packages and versions of the originals) and one
# folder per reference under src/refs/. Neither is in the public copy.
set -euo pipefail
cd "$(dirname "$0")"
if [ ! -f package.json ]; then
  echo "package.json is missing: the originals are listed only in the private research repository" >&2
  exit 1
fi
if [ ! -f src/refs/index.js ] || ! ls src/refs/*/index.* >/dev/null 2>&1; then
  echo "src/refs/ holds no references" >&2
  exit 1
fi
command -v node >/dev/null || { echo "node is not installed" >&2; exit 1; }
if [ -f package-lock.json ]; then npm ci --no-audit --no-fund; else npm install --no-audit --no-fund; fi
python3 -I coverage.py || true
