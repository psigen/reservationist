#!/usr/bin/env bash
set -euo pipefail

# Generate protobuf/grpc artifacts using Buf from a Docker container.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

"${SCRIPT_DIR}/buf.sh" generate
