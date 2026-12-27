#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TIS_DIR="${ROOT_DIR}/.local/tis"

echo "[1/4] Ensure TIS installed"
"${ROOT_DIR}/scripts/tis_bootstrap.sh"

echo "[2/4] Starting TIS on localhost:1337"
cd "${TIS_DIR}"

TIS_LOG="${TIS_DIR}/tis.log"
: >"${TIS_LOG}"

start_tis()
{
    npx c2pa-test-image-service --port 1337 >>"${TIS_LOG}" 2>&1 &
    TIS_PID="$!"
}

start_tis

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

tis_is_ready()
{
    curl -fsSL "http://localhost:1337/" >/dev/null 2>&1
}

DEADLINE=$((SECONDS + 60))
while ! tis_is_ready && ((SECONDS < DEADLINE))
do
    # TIS exits if the public timestamp server it signs with doesn't answer.
    if ! kill -0 "${TIS_PID}" 2>/dev/null
    then
        echo "TIS stopped early, starting it again" >&2
        sleep 2
        start_tis
    fi
    sleep 0.2
done

if ! tis_is_ready
then
    echo "TIS did not become ready at http://localhost:1337" >&2
    tail -n 20 "${TIS_LOG}" >&2
    exit 1
fi

echo "[3/4] Creating verification-state vectors"
"${ROOT_DIR}/scripts/make_verification_vectors.sh"

echo "[4/4] Creating batch sets"
"${ROOT_DIR}/scripts/make_batch_sets.sh"

echo "Done. Fixtures created under:"
echo "  ${ROOT_DIR}/.local/fixtures/"
