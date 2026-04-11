## scripts/make_batch_sets.sh

## Create C2PA batch sets for testing
#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

SRC_DIR="${ROOT_DIR}/.local/fixtures/c2pa/verification_states"
OUT_DIR="${ROOT_DIR}/.local/fixtures/batch_sets"

require_file()
{
    local path="$1"

    if [[ ! -f "${path}" ]]
    then
        echo "Missing required file: ${path}" >&2
        exit 1
    fi
}

copy()
{
    local src="$1"
    local dst="$2"

    mkdir -p "$(dirname "${dst}")"
    cp "${src}" "${dst}"
}

echo "Creating batch sets in ${OUT_DIR}"

require_file "${SRC_DIR}/verified_intact.jpg"
require_file "${SRC_DIR}/unsigned.jpg"
require_file "${SRC_DIR}/tampered.jpg"
require_file "${SRC_DIR}/binary_diff_but_signed.jpg"
require_file "${SRC_DIR}/unverifiable.jpg"
require_file "${SRC_DIR}/header_only.jpg"
require_file "${SRC_DIR}/truncated.jpg"

mkdir -p "${OUT_DIR}"

# all_good
copy "${SRC_DIR}/unsigned.jpg"        "${OUT_DIR}/all_good/unsigned.jpg"
copy "${SRC_DIR}/verified_intact.jpg" "${OUT_DIR}/all_good/verified_intact.jpg"
copy "${SRC_DIR}/binary_diff_but_signed.jpg"         "${OUT_DIR}/unverifiable_only/binary_diff_but_signed.jpg"

# mixed_integrity
copy "${SRC_DIR}/binary_diff_but_signed.jpg"         "${OUT_DIR}/mixed_integrity/binary_diff_but_signed.jpg"
copy "${SRC_DIR}/tampered.jpg"        "${OUT_DIR}/mixed_integrity/tampered.jpg"
copy "${SRC_DIR}/unsigned.jpg"        "${OUT_DIR}/mixed_integrity/unsigned.jpg"
copy "${SRC_DIR}/verified_intact.jpg" "${OUT_DIR}/mixed_integrity/verified_intact.jpg"

# mixed_with_noise (same files + checksum)
copy "${SRC_DIR}/binary_diff_but_signed.jpg"         "${OUT_DIR}/mixed_with_noise/binary_diff_but_signed.jpg"
copy "${SRC_DIR}/tampered.jpg"        "${OUT_DIR}/mixed_with_noise/tampered.jpg"
copy "${SRC_DIR}/unsigned.jpg"        "${OUT_DIR}/mixed_with_noise/unsigned.jpg"
copy "${SRC_DIR}/verified_intact.jpg" "${OUT_DIR}/mixed_with_noise/verified_intact.jpg"
(
    cd "${OUT_DIR}/mixed_with_noise"
    shasum -a 256 *.jpg > SHA256SUMS.txt
)

# extension_edge_cases (includes a txt file)
copy "${SRC_DIR}/binary_diff_but_signed.jpg"         "${OUT_DIR}/extension_edge_cases/binary_diff_but_signed.jpg"
copy "${SRC_DIR}/unsigned.jpg"        "${OUT_DIR}/extension_edge_cases/unsigned.jpg"
copy "${SRC_DIR}/verified_intact.jpg" "${OUT_DIR}/extension_edge_cases/verified_intact.jpg"
printf "This directory intentionally includes non-image and odd-extension files.\n" > "${OUT_DIR}/extension_edge_cases/readme.txt"

# nested
copy "${SRC_DIR}/tampered.jpg"        "${OUT_DIR}/nested/level1/tampered.jpg"
copy "${SRC_DIR}/unsigned.jpg"        "${OUT_DIR}/nested/level1/unsigned.jpg"
copy "${SRC_DIR}/binary_diff_but_signed.jpg"         "${OUT_DIR}/nested/level1/level2/binary_diff_but_signed.jpg"

# tampered_only
copy "${SRC_DIR}/tampered.jpg"        "${OUT_DIR}/tampered_only/tampered.jpg"

# unverifiable_only
copy "${SRC_DIR}/header_only.jpg"     "${OUT_DIR}/unverifiable_only/header_only.jpg"
copy "${SRC_DIR}/truncated.jpg"       "${OUT_DIR}/unverifiable_only/truncated.jpg"
copy "${SRC_DIR}/unverifiable.jpg"    "${OUT_DIR}/unverifiable_only/unverifiable.jpg"

echo "Done. Batch sets created:"
ls -lah "${OUT_DIR}"