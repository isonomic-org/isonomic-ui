#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The reference harness that parity runs compare against, and the files kept
# with it.
#
#   reference.sh start <checkout dir>   set it up and serve it on PARITY_REF_URL
#   reference.sh files <checkout dir>   point the QA tools at its specs and notes
#   reference.sh clean <checkout dir>   stop it and delete every file of it
#
# None of it is in this repository. The workflow checks it out into
# <checkout dir>, which must hold:
#
#   setup.sh           installs what the harness needs
#   serve.sh <port>    serves it on 127.0.0.1:<port> until killed
#   specs/<slug>.yaml  the parity specs
#   review/notes.yaml  findings already looked at
#   review/issues.json the open QA issues, for the status table and the retest
#
# The harness's output goes to a log inside its own folder, never to the job
# log. `start` writes `harness=ready` or `harness=missing` to GITHUB_OUTPUT.
#
# `files` writes PARITY_SPECS and QA_REVIEW to GITHUB_ENV for the steps that
# follow, and `files=ready` to GITHUB_OUTPUT. When a spec or either review
# file is not there it names what is missing as an error, writes
# `files=missing` and exits 1: a checkout without them would quietly drop
# every parity check and every reviewed finding from the run.
set -uo pipefail
cmd=$1
dir=$2
url=${PARITY_REF_URL:-http://127.0.0.1:5173}
port=${url##*:}
port=${port%%/*}
out=${GITHUB_OUTPUT:-/dev/null}
env_out=${GITHUB_ENV:-/dev/null}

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
  files)
    missing=""
    ls "$dir"/specs/*.yaml > /dev/null 2>&1 || missing="specs/*.yaml"
    for f in review/notes.yaml review/issues.json; do
      [ -f "$dir/$f" ] || missing="${missing:+$missing, }$f"
    done
    if [ -n "$missing" ]; then
      echo "::error::the reference checkout has no $missing"
      echo "files=missing" >> "$out"
      exit 1
    fi
    # Windows Python wants a drive path, which `pwd -W` gives there.
    abs=$(cd "$dir" && { pwd -W 2>/dev/null || pwd; })
    {
      echo "PARITY_SPECS=$abs/specs"
      echo "QA_REVIEW=$abs/review"
    } >> "$env_out"
    echo "files=ready" >> "$out"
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
