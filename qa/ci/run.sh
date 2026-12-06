#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# One shard of the component QA run, the same on Linux and macOS.
#
#   QA_SLUGS="card model-picker"  only these (empty: every story)
#   QA_SHARD=0 QA_SHARDS=5        keep every QA_SHARDS-th story from QA_SHARD
#   QA_PARITY=1                   also run the parity checks (the harness must be up)
#   QA_SCALES="1 2"               screen scales for the parity checks (default 1)
#   run.sh <out dir>
#
# Writes <out>/qa (stories, status.md) and, with parity, <out>/parity-<scale>x.
# Exits 0 unless the tools themselves broke; verdicts live in the reports.
set -uo pipefail
out=$(mkdir -p "$1" && cd "$1" && pwd)
cd "$(dirname "$0")/.."

cargo build -q -p qa-gallery -p qa-runner || exit 1
all=$(cargo run -q -p qa-runner -- list) || exit 1
if [ -n "${QA_SLUGS:-}" ]; then
  want=$(for s in $QA_SLUGS; do grep -qx -- "$s" <<< "$all" && echo "$s"; done)
else
  want=$all
fi
want=$(echo $want | "${PYTHON:-python3}" -X utf8 -I ci/plan.py shard --index "${QA_SHARD:-0}" --of "${QA_SHARDS:-1}")
if [ -z "$want" ]; then
  echo "no stories in this shard"
  exit 0
fi
echo "stories: $want"

cargo run -q -p qa-runner -- run $want --out "$out/qa" || true
"${PYTHON:-python3}" -X utf8 -I report/status.py --run "$out/qa" --issues "${QA_REVIEW:-review}/issues.json" > "$out/qa/status.md" || true

if [ "${QA_PARITY:-0}" = 1 ]; then
  pairs=$(echo $want | "${PYTHON:-python3}" -X utf8 -I ci/plan.py parity)
  if [ -n "$pairs" ]; then
    echo "parity: $pairs"
    for sc in ${QA_SCALES:-1}; do
      p="$out/parity-${sc}x"
      "${PYTHON:-python3}" -X utf8 -I parity/parity.py run $pairs --scale "$sc" --out "$p" || true
      "${PYTHON:-python3}" -X utf8 -I parity/states.py $pairs --scale "$sc" --out "$p" || true
      "${PYTHON:-python3}" -X utf8 -I parity/report.py --out "$p" || true
    done
  fi
fi
exit 0
