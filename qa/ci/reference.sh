#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The reference harness that parity runs compare against, and the optional
# inputs that come with it.
#
#   reference.sh start <checkout dir>   set it up and serve it on PARITY_REF_URL
#   reference.sh files <checkout dir>   point the QA tools at its specs and notes
#   reference.sh clean <checkout dir> [<folder>]
#                                       stop it and delete every file of it
#
# The workflow checks it out into <checkout dir>, which may hold:
#
#   setup.sh           installs what the harness needs
#   serve.sh <port>    serves it on 127.0.0.1:<port> until killed
#   specs/<slug>.yaml  the parity specs
#   review/notes.yaml  findings already looked at
#   review/issues.json the open QA issues, for the status table and the retest
#
# <checkout dir> may be relative to the folder the command is run from. `start`
# keeps the server's pid in <checkout dir>/.serve.pid, wherever that is.
#
# `clean` stops the server `start` left running in <checkout dir>, then deletes
# <folder>, or <checkout dir> when no folder is given. The workflow names the
# folder it checked out into, since <checkout dir> may be a folder inside it.
#
# The harness's output goes to a log inside its own folder, never to the job
# log. `start` writes `harness=ready` or `harness=missing` to GITHUB_OUTPUT.
#
# `files` writes PARITY_SPECS and QA_REVIEW to GITHUB_ENV for the steps that
# follow, each only when its folder holds something, and `files=ready` to
# GITHUB_OUTPUT. When a spec or either review file is not there it names what
# is missing in a warning and writes `files=missing`, so the run says which
# parity checks and reviewed findings it went without. It never fails: every
# tool works without these files.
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
    # The logs and the pid file are named from inside the folder, so that a
    # <checkout dir> given relative to the caller's folder still gets them
    # where `clean` looks for the pid file.
    if ! (cd "$dir" && ./setup.sh > .setup.log 2>&1); then
      echo "::warning::reference harness setup failed; parity checks skipped"
      echo "harness=missing" >> "$out"
      exit 0
    fi
    (cd "$dir" && { nohup ./serve.sh "$port" > .serve.log 2>&1 & echo $! > .serve.pid; })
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
      echo "::warning::the reference checkout has no $missing; the checks that read them are left out"
      echo "files=missing" >> "$out"
    else
      echo "files=ready" >> "$out"
    fi
    [ -d "$dir" ] || exit 0
    # Windows Python wants a drive path, which `pwd -W` gives there.
    abs=$(cd "$dir" && { pwd -W 2>/dev/null || pwd; })
    if ls "$dir"/specs/*.yaml > /dev/null 2>&1; then
      echo "PARITY_SPECS=$abs/specs" >> "$env_out"
    fi
    if [ -f "$dir/review/notes.yaml" ] || [ -f "$dir/review/issues.json" ]; then
      echo "QA_REVIEW=$abs/review" >> "$env_out"
    fi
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
    rm -rf "${3:-$dir}"
    ;;
esac
exit 0
