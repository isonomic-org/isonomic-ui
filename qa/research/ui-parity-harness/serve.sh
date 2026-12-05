#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Serve the harness on 127.0.0.1:<port> until killed (qa/ci/reference.sh).
set -euo pipefail
cd "$(dirname "$0")"
port=${1:?usage: serve.sh <port>}
# The private package.json defines `serve`: a module dev server for index.html
# that binds 127.0.0.1 and fails rather than pick another port.
exec npm run --silent serve -- --host 127.0.0.1 --port "$port" --strictPort
