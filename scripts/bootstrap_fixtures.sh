#!/usr/bin/env bash
# Creates the test images in .local/fixtures from the committed ones in verifier-core/tests/media.
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

"${SCRIPTS_DIR}/make_verification_vectors.sh"
"${SCRIPTS_DIR}/make_batch_sets.sh"
