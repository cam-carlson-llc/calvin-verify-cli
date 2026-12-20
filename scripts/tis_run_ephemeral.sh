#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TIS_DIR="${ROOT_DIR}/.local/tis"

cd "${TIS_DIR}"

npx c2pa-test-image-service --port 1337 >/dev/null 2>&1 &
TIS_PID="$!"

cleanup()
{
    kill "${TIS_PID}" >/dev/null 2>&1 || true
}
trap cleanup EXIT

for _ in {1..50}
do
    if curl -fsSL "http://localhost:1337/" >/dev/null 2>&1
    then
        exec "$@"
    fi
    sleep 0.2
done

echo "TIS did not become ready at http://localhost:1337" >&2
exit 1
