#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Copy one QA output folder to the results bucket.
#
#   store.sh <folder> <key prefix>
#
# QA_STORE_BUCKET names the bucket and QA_STORE_REGION its region. Without a
# bucket it warns and exits 0.
#
# Credentials, in order: the role in QA_STORE_ROLE, assumed with this job's
# own identity token (no stored keys); otherwise whatever the machine already
# has, such as a CI Mac's instance role. With neither, it warns and exits 0,
# so a missing bucket never fails the QA run itself.
set -euo pipefail
dir=$1
prefix=$2
bucket=${QA_STORE_BUCKET:-}
if [ -n "${QA_STORE_REGION:-}" ]; then
  export AWS_REGION=$QA_STORE_REGION
fi

if [ -z "$bucket" ]; then
  echo "::warning::QA_STORE_BUCKET is not set; results were not stored"
  exit 0
fi

if [ ! -d "$dir" ]; then
  echo "::warning::$dir does not exist: an earlier step failed before any results were written"
  exit 0
fi
if ! command -v aws >/dev/null; then
  echo "::warning::no storage command line on this machine; results were not stored"
  exit 0
fi
if [ -n "${QA_STORE_ROLE:-}" ] && [ -n "${ACTIONS_ID_TOKEN_REQUEST_URL:-}" ]; then
  token_file=$(mktemp)
  curl -fsS -H "Authorization: bearer $ACTIONS_ID_TOKEN_REQUEST_TOKEN" \
    "$ACTIONS_ID_TOKEN_REQUEST_URL&audience=sts.amazonaws.com" \
    | "${PYTHON:-python3}" -I -c 'import json,sys; print(json.load(sys.stdin)["value"])' > "$token_file"
  export AWS_ROLE_ARN=$QA_STORE_ROLE AWS_WEB_IDENTITY_TOKEN_FILE=$token_file
  export AWS_ROLE_SESSION_NAME="qa-${GITHUB_RUN_ID:-local}"
fi
# The storage tool's own messages name the bucket and the account, so none of
# them reach the job log: only the folder is named there.
if ! aws sts get-caller-identity >/dev/null 2>&1; then
  echo "::warning::no credentials for the results bucket; results were not stored"
  exit 0
fi
if ! aws s3 cp --recursive --only-show-errors "$dir" "s3://$bucket/$prefix/" >/dev/null 2>&1; then
  echo "::error::the results could not be copied to $prefix/"
  exit 1
fi
echo "stored under $prefix/"
