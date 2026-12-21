#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/.local/fixtures/c2pa/verification_states"

cd "${ROOT_DIR}"
mkdir -p "${OUT_DIR}"

echo "Creating C2PA verification-state vectors in ${OUT_DIR}"

echo "[VERIFIED_INTACT] Download signed image from local TIS"
curl -fsSL "http://localhost:1337/" \
    -o "${OUT_DIR}/verified_intact.jpg"

echo "[TAMPERED] Modify file bytes while preserving structure"
cp "${OUT_DIR}/verified_intact.jpg" "${OUT_DIR}/tampered.jpg"
printf "C2PA_TAMPER_APPEND" >> "${OUT_DIR}/tampered.jpg"

echo "[UNSIGNED] Download known unsigned JPEG"
curl -fsSL -A "c2pa-test-fixtures/1.0" "https://upload.wikimedia.org/wikipedia/commons/3/3f/JPEG_example_flower.jpg" \
    -o "${OUT_DIR}/unsigned.jpg"

echo "[UNVERIFIABLE] Hard truncate signed image"
OUT_DIR="${OUT_DIR}" python3 - << 'PY'
from pathlib import Path
import os

out_dir = Path(os.environ["OUT_DIR"])
src = out_dir / "verified_intact.jpg"

data = src.read_bytes()

dst = out_dir / "unverifiable.jpg"
dst.write_bytes(data[: max(256, len(data)//10) ])
print(f"Wrote {dst} ({dst.stat().st_size} bytes)")
PY

echo "[TRUNCATED] Truncate roughly half"
OUT_DIR="${OUT_DIR}" python3 - << 'PY'
from pathlib import Path
import os

out_dir = Path(os.environ["OUT_DIR"])
src = out_dir / "verified_intact.jpg"

data = src.read_bytes()
dst = out_dir / "truncated.jpg"
dst.write_bytes(data[: max(1024, len(data)//2) ])
print(f"Wrote {dst} ({dst.stat().st_size} bytes)")
PY

echo "[HEADER_ONLY] Keep only header bytes"
OUT_DIR="${OUT_DIR}" python3 - << 'PY'
from pathlib import Path
import os

out_dir = Path(os.environ["OUT_DIR"])
src = out_dir / "verified_intact.jpg"

data = src.read_bytes()
dst = out_dir / "header_only.jpg"
dst.write_bytes(data[: 64 ])
print(f"Wrote {dst} ({dst.stat().st_size} bytes)")
PY

echo "[CORRUPT] Flip some bytes in the middle"
OUT_DIR="${OUT_DIR}" python3 - << 'PY'
from pathlib import Path
import os

out_dir = Path(os.environ["OUT_DIR"])
src = out_dir / "verified_intact.jpg"

data = bytearray(src.read_bytes())

if len(data) < 2048:
    raise SystemExit("source image too small to alter safely")

mid = len(data) // 2
for i in range(mid, mid + 64):
    data[i] = (data[i] ^ 0xFF) & 0xFF

dst = out_dir / "binary_diff_but_signed.jpg"
dst.write_bytes(data)
print(f"Wrote {dst} ({dst.stat().st_size} bytes)")
PY

echo "[UNSUPPORTED] Write non-image payload"
printf "this is not an image\n" > "${OUT_DIR}/unsupported.txt"

echo "Recording checksums"
SHA256_CMD="shasum -a 256"
if ! command -v shasum >/dev/null 2>&1
then
    SHA256_CMD="sha256sum"
fi

(
    cd "${OUT_DIR}"
    ${SHA256_CMD} verified_intact.jpg tampered.jpg unsigned.jpg unverifiable.jpg truncated.jpg header_only.jpg binary_diff_but_signed.jpg unsupported.txt > SHA256SUMS.txt
)

echo "Done. Vector files:"
ls -lh "${OUT_DIR}"
