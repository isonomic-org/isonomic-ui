#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Start the private reference harness that parity runs compare against.
#
#   reference.sh start <checkout dir>   set it up and serve it on PARITY_REF_URL
#   reference.sh clean <checkout dir>   stop it and delete every file of it
#
# The harness is not in this repository. The workflow checks it out from a
# private repository into <checkout dir>, which must hold `setup.sh` (install
# its dependencies and fetch the originals' public source into its own folder)
# and `serve.sh <port>` (serve on 127.0.0.1:<port> until killed). Its output
# goes to a log inside its own folder, never to the public job log. `start`
# prints `ready` or `missing` as the last line of GITHUB_OUTPUT's `harness`.
set -uo pipefail
cmd=$1
dir=$2
url=${PARITY_REF_URL:-http://127.0.0.1:5173}
port=${url##*:}
port=${port%%/*}
out=${GITHUB_OUTPUT:-/dev/null}

case $cmd in
  start)
    if [ ! -x "$dir/setup.sh" ] || [ ! -x "$dir/serve.sh" ]; then
      echo "::warning::reference harness not available; parity checks skipped"
      echo "harness=missing" >> "$out"
      exit 0
    fi
    if ! (cd "$dir" && ./setup.sh > "$dir/.setup.log" 2>&1); then
      echo "::warning::reference harness setup failed; parity checks skipped"
      echo "harness=missing" >> "$out"
      exit 0
    fi
    (cd "$dir" && nohup ./serve.sh "$port" > "$dir/.serve.log" 2>&1 & echo $! > "$dir/.serve.pid")
    for _ in $(seq 1 90); do
      if curl -fsS -o /dev/null "$url"; then
        echo "harness=ready" >> "$out"
        exit 0
      fi
      sleep 2
    done
    echo "::warning::reference harness did not answer; parity checks skipped"
    echo "harness=missing" >> "$out"
    ;;
  clean)
    if [ -f "$dir/.serve.pid" ]; then
      pkill -P "$(cat "$dir/.serve.pid")" 2>/dev/null
      kill "$(cat "$dir/.serve.pid")" 2>/dev/null
    fi
    # On Windows the server runs as native processes the shell cannot signal:
    # stop whatever still listens on the harness port.
    if command -v powershell.exe >/dev/null; then
      powershell.exe -NoProfile -Command "Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue | ForEach-Object { Stop-Process -Id \$_.OwningProcess -Force -ErrorAction SilentlyContinue }" >/dev/null 2>&1
    fi
    rm -rf "$dir"
    ;;
esac
exit 0
