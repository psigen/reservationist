#!/usr/bin/env bash
set -euo pipefail

# Run Buf in Docker with the repo mounted as the working directory.
# Usage: ./scripts/buf.sh <buf args...>

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
BUF_IMAGE="bufbuild/buf:1.45.0"
CACHE_DIR="${REPO_ROOT}/.cache/buf"

if ! command -v docker >/dev/null 2>&1; then
  echo "error: docker is required to run buf via container" >&2
  exit 1
fi

mkdir -p "${CACHE_DIR}"

exec docker run --rm \
  -u "$(id -u):$(id -g)" \
  -v "${REPO_ROOT}:/workspace" \
  -e XDG_CACHE_HOME=/workspace/.cache \
  -e BUF_CACHE_DIR=/workspace/.cache/buf \
  -w /workspace \
  "${BUF_IMAGE}" "$@"
