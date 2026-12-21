#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TIS_DIR="${ROOT_DIR}/.local/tis"

echo "[1/4] Ensure TIS installed"
"${ROOT_DIR}/scripts/tis_bootstrap.sh"

echo "[2/4] Starting TIS on localhost:1337"
cd "${TIS_DIR}"

# Start TIS in its own process group so we can kill the whole tree (npx spawns children)
npx c2pa-test-image-service --port 1337 >/dev/null 2>&1 &
TIS_PID="$!"

cleanup()
{
    echo "[cleanup] Stopping TIS (pid=${TIS_PID})"

    # Try polite stop
    kill "${TIS_PID}" >/dev/null 2>&1 || true

    # mac: ensure anything still bound to 1337 is gone
    if command -v lsof >/dev/null 2>&1
    then
        EXISTING_PID="$(lsof -t -i tcp:1337 || true)"
        if [[ -n "${EXISTING_PID}" ]]
        then
            kill -KILL ${EXISTING_PID} >/dev/null 2>&1 || true
        fi
    fi
}

trap cleanup EXIT


for _ in {1..150}
do
    if curl -fsSL "http://localhost:1337/" >/dev/null 2>&1
    then
        break
    fi
    sleep 0.2
done

if ! curl -fsSL "http://localhost:1337/" >/dev/null 2>&1
then
    echo "TIS did not become ready at http://localhost:1337" >&2
    exit 1
fi

echo "[3/4] Creating verification-state vectors"
"${ROOT_DIR}/scripts/make_verification_vectors.sh"

echo "[4/4] Creating batch sets"
"${ROOT_DIR}/scripts/make_batch_sets.sh"

echo "Done. Fixtures created under:"
echo "  ${ROOT_DIR}/.local/fixtures/"
