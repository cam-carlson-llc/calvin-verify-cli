# scripts/tis_bootstrap.sh
#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TIS_DIR="${ROOT_DIR}/.local/tis"

mkdir -p "${TIS_DIR}"
cd "${TIS_DIR}"

if [ ! -f package.json ]
then
    npm init -y > /dev/null
fi

if [ ! -d node_modules/c2pa-test-image-service ]
then
    npm install c2pa-test-image-service
fi

echo "TIS ready in ${TIS_DIR}"
