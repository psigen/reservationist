#!/usr/bin/env bash
set -euo pipefail

# Lint protobuf definitions using Buf from a Docker container.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

"${SCRIPT_DIR}/buf.sh" lint
