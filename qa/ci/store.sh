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
# has, such as a CI Mac's instance role. When neither gives an identity it
# warns with the cause and exits 0, so a missing bucket never fails the QA run
# itself. A copy that fails with an identity is an error, also with its cause.
#
# The storage tool's own messages name the bucket and the account, so they
# never reach the job log. `cause` turns them into a sentence that names
# neither: a missing region, missing credentials, an endpoint that does not
# answer, or the error code the service gave and the call it gave it to.
set -euo pipefail
dir=$1
prefix=$2
bucket=${QA_STORE_BUCKET:-}
if [ -n "${QA_STORE_REGION:-}" ]; then
  export AWS_REGION=$QA_STORE_REGION
fi

# Why a storage call failed, from what the tool printed. Only fixed words, an
# error code and a call name come out, each made of letters, digits and dots.
cause() {
  local code='\(([A-Za-z0-9.]+)\) when calling the ([A-Za-z0-9]+) operation'
  if [[ $1 == *"must specify a region"* ]]; then
    echo "no region is set: set QA_STORE_REGION"
  elif [[ $1 == *"Unable to locate credentials"* ]]; then
    echo "the machine has no credentials and no role was assumed: set QA_STORE_ROLE"
  elif [[ $1 =~ $code ]]; then
    echo "the service answered ${BASH_REMATCH[1]} to ${BASH_REMATCH[2]}"
  elif [[ $1 == *"Could not connect to the endpoint"* ]]; then
    echo "the service did not answer: check QA_STORE_REGION"
  else
    echo "the storage tool gave no cause that can be shown here"
  fi
}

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
if ! said=$(aws sts get-caller-identity 2>&1 >/dev/null); then
  echo "::warning::no identity for the results bucket ($(cause "$said")); results were not stored"
  exit 0
fi
if ! said=$(aws s3 cp --recursive --only-show-errors "$dir" "s3://$bucket/$prefix/" 2>&1 >/dev/null); then
  echo "::error::the results could not be copied to $prefix/ ($(cause "$said"))"
  exit 1
fi
echo "stored under $prefix/"
