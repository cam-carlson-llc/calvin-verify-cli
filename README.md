# calverify

[![CI](https://github.com/cam-carlson-llc/calvin-verify-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/cam-carlson-llc/calvin-verify-cli/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/cam-carlson-llc/calvin-verify-cli)](https://github.com/cam-carlson-llc/calvin-verify-cli/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

`calverify` checks the [C2PA](https://c2pa.org) Content Credentials embedded in media files and reports whether the signed record still matches the file. It runs offline, never modifies your files, and gives the same file the same status every time.

It is built for batch scanning, scripts and CI pipelines. A browser version that runs the same engine is at [calverify.com](https://calverify.com).

```console
$ calverify photos/
✓ Integrity validated  photos/harbor.jpg
✗ Validation failed    photos/market.jpg
    File contents check: The file's contents don't match what the signed record expects.
- No provenance found  photos/skyline.jpg

3 files checked: 1 tampered, 1 unsigned, 1 verified intact
```

## What it does and doesn't tell you

`calverify` reports **cryptographic facts** about provenance metadata: whether a C2PA record is present, whether it is bound to the file's bytes, and whether its signature validates.

It does **not** tell you whether content is true, accurate or trustworthy, and it does not decide whether a signer should be trusted. A file with no C2PA record is reported as `UNSIGNED`, which means unknown, not suspicious. See [docs/TRUST_AND_LIMITS.md](docs/TRUST_AND_LIMITS.md) for the full boundary.

## Install

### Homebrew (macOS and Linux)

```bash
brew install cam-carlson-llc/calverify/calverify
```

### Prebuilt binaries

Each [release](https://github.com/cam-carlson-llc/calvin-verify-cli/releases/latest) includes binaries for:

| Platform | File |
| --- | --- |
| macOS, Apple silicon | `calverify-vX.Y.Z-aarch64-apple-darwin` |
| macOS, Intel | `calverify-vX.Y.Z-x86_64-apple-darwin` |
| Linux, x86_64 | `calverify-vX.Y.Z-x86_64-unknown-linux-musl` |
| Linux, ARM64 | `calverify-vX.Y.Z-aarch64-unknown-linux-musl` |
| Windows, x86_64 | `calverify-vX.Y.Z-x86_64-pc-windows-msvc.exe` |

Linux binaries are statically linked and run on any distribution.

Every binary ships with a `.sha256` checksum file and a signed [build provenance attestation](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations) from GitHub Actions. To download and check a binary on macOS or Linux:

```bash
BASE=https://github.com/cam-carlson-llc/calvin-verify-cli/releases/latest/download
FILE=calverify-vX.Y.Z-aarch64-apple-darwin
curl -LO "$BASE/$FILE" -LO "$BASE/$FILE.sha256"
shasum -a 256 -c "$FILE.sha256"
chmod +x "$FILE"
sudo mv "$FILE" /usr/local/bin/calverify
```

The binaries are not notarized by Apple. If you download one with a web browser instead, macOS blocks it on first run. Clear that with `xattr -d com.apple.quarantine calverify`. Homebrew and `curl` downloads are not affected.

On Windows (PowerShell), compare the hash with the contents of the `.sha256` file:

```powershell
(Get-FileHash .\calverify-vX.Y.Z-x86_64-pc-windows-msvc.exe -Algorithm SHA256).Hash
```

To confirm a binary was built by this repository's release workflow, use the [GitHub CLI](https://cli.github.com):

```bash
gh attestation verify calverify-vX.Y.Z-aarch64-apple-darwin --repo cam-carlson-llc/calvin-verify-cli
```

### From source

Requires Rust 1.88 or later.

```bash
cargo install --locked --path verifier-cli
```

## Usage

```text
calverify [OPTIONS] <INPUT>...
```

Each `<INPUT>` is a file or a directory. Use `-` to read one file from standard input.

In a terminal, `calverify` prints a short text result. When its output is piped or saved, it writes JSON. Use `--format` to choose.

```bash
# One file, or several files and folders
calverify photo.jpg
calverify photo.jpg scan.pdf ./media

# Everything known about one file
calverify photo.jpg --verbose

# List only the files that failed
calverify ./media --recursive --only tampered

# Leave some folders out
calverify ~/Downloads --recursive --exclude '*.app'

# Use the exit code alone in a script
calverify ./media --recursive --quiet

# Check piped input
curl -s https://example.com/photo.jpg | calverify -

# A whole directory tree as JSON Lines, without the raw manifest
calverify ./media --recursive --format jsonl --no-manifest

# Only some files
calverify ./media --recursive --glob '**/*.{jpg,png}'

# Write a report file and copy each file into a folder named after its status
calverify ./media --recursive --out ./reports/ --sort-to ./sorted
```

### Options

| Option | Description |
| --- | --- |
| `-R`, `--recursive` | Recurse into subdirectories. |
| `--glob <PATTERNS>` | Comma-separated glob patterns, for example `'*.jpg,press/*.{png,webp}'`. A pattern can match a file name or its path inside the directory. |
| `--exclude <PATTERNS>` | Skip files and directories matching these comma-separated patterns, for example `'*.app,drafts'`. |
| `--format <FORMAT>` | `human`, `json-pretty`, `json` or `jsonl`. The default is `human` in a terminal and `json-pretty` otherwise. `human` is for reading, not parsing. |
| `-v`, `--verbose` | Show every detail in `human` output: checks, certificates, identities and history. |
| `-q`, `--quiet` | Print only errors and warnings. The exit code gives the outcome, and `--out` still writes its report. |
| `--only <STATUS>` | Report only these comma-separated statuses, for example `tampered,unverifiable`. Every file is still checked and counts toward the summary and exit code. |
| `--trust-list <FILE>` | Also show whether each signer is on a list of certificates you supply. See [Trust lists](#trust-lists). |
| `--no-manifest` | Leave out `manifest_json`. |
| `--no-assertions` | Leave out `assertions`. |
| `--no-certificates` | Leave out the signer's certificate chain. |
| `-o`, `--out [PATH]` | Write the report to a file. With no value, writes `calverify-results.<ext>` in the current directory, numbering it if the name is taken. A `PATH` ending in `/` is a directory. An existing file is never overwritten. |
| `--sort-to <DIR>` | Copy each input file into `verified_intact/`, `tampered/`, `unsigned/`, `unverifiable/` or `unsupported/` under `DIR`. Originals are never moved or changed. These folders are skipped if they are inside a directory being scanned, and a warning names any that already have files. |
| `--completions <SHELL>` | Print a completion script for `bash`, `zsh`, `fish`, `powershell` or `elvish`. Homebrew installs these for you. |
| `--man` | Print the manual page. |
| `-V`, `--version` | Print the version. |

### Supported files

| Kind | Formats |
| --- | --- |
| Images | JPEG, PNG, WebP, GIF, TIFF, HEIC, HEIF, AVIF |
| Video | MP4, M4V, MOV |
| Audio | WAV, M4A |
| Documents | PDF |

Other files in a directory are skipped. A file you name directly is always checked, and reported as `UNSUPPORTED` if its format is not one of these.

Colors are turned off when output is not a terminal or when `NO_COLOR` is set.

## Statuses

| Status | Meaning |
| --- | --- |
| `VERIFIED_INTACT` | A C2PA record is present and its integrity checks pass for this file. |
| `TAMPERED` | A C2PA record is present but the file no longer matches it, or its signature fails. |
| `UNSIGNED` | No C2PA record was found. |
| `UNVERIFIABLE` | A record was found but could not be evaluated, for example because it is damaged or stored online. |
| `UNSUPPORTED` | The file's contents are not a supported format. |

`VERIFIED_INTACT` describes the bytes the record covers. It does not promise that no byte in the file has changed, and it does not mean the signer is recognized: an untrusted signing certificate is reported in the validation details (for example `signingCredential.untrusted`) but does not change the status.

## Trust lists

By default `calverify` has no list of signers, so it doesn't recognize any of them. To check signers against a list you choose, pass a PEM file of certificates:

```console
$ calverify photo.jpg --trust-list signers.pem
✓ Integrity validated  photo.jpg
  The signed record passed the check and matches this file. This doesn't tell you whether the content is accurate.
  Signing credential: Example Camera
  Certificate issuer: Example Corp
  Your trust list: The signer is on your list
  Add --verbose for the full record.
```

- A CA certificate on the list covers every signer whose certificate it issued. Any other certificate covers only itself.
- The list is read from your disk and never downloaded or updated for you. The C2PA publishes [its own list](https://github.com/c2pa-org/conformance-public/tree/main/trust-list), which you can download and use here.
- A match means the signer's certificate leads to your list, nothing more. It doesn't check whether a certificate expired or was cancelled, and it doesn't make the content accurate.
- The list never changes a file's status or the exit code. In JSON, `validation.credential` is `recognized` when the signer is on your list. `validation.evidence` and `manifest_json` don't take the list into account.
- Only this file's signer is compared, not time services or the signers of earlier records.

To list signed files without a valid match:

```bash
calverify ./media --recursive --trust-list signers.pem --format jsonl \
  | jq -r 'select(.validation and .validation.credential != "recognized") | .path'
```

## Output

JSON output is a stable, versioned contract. `json` and `json-pretty` print an array of records, `jsonl` prints one record per line.

```json
{
  "schema_version": "1.2",
  "path": "photo.jpg",
  "media_type": "image/jpeg",
  "byte_length": 1325271,
  "status": "TAMPERED",
  "reason": null,
  "manifest_json": "…",
  "checks": [{ "type": "c2pa_integrity", "result": "fail" }],
  "warnings": [],
  "signer": { "…": "…" },
  "certificates": { "chain": [ "…" ] },
  "assertions": [ "…" ],
  "identities": [],
  "validation": { "…": "…" },
  "history": [ "…" ]
}
```

Every field is always present. Provenance details such as `signer`, `identities` and `history` are reported as found in the file and never change `status`. The full definitions are in [docs/OUTPUT_CONTRACT.md](docs/OUTPUT_CONTRACT.md).

## Exit codes

Each code means the same thing for one file or a whole directory. A batch exits with its worst outcome, and a tool error outranks any verification result, so a run that skipped a file or lost output never exits `0`.

| Code | Meaning |
| --- | --- |
| `0` | Only `VERIFIED_INTACT` or `UNSIGNED` |
| `1` | At least one `UNVERIFIABLE` or `UNSUPPORTED`, none `TAMPERED` |
| `2` | At least one `TAMPERED` |
| `64` | Invalid arguments (unknown option, missing input, invalid pattern, unusable trust list) |
| `66` | An input or the trust list doesn't exist, a file couldn't be read, or no files matched |
| `73` | The report or `--sort-to` directory couldn't be created, or `--out` names an existing file |
| `74` | Writing the report or copying a file failed partway through |

Tool error values follow BSD `sysexits.h`, so they never overlap with a result.

## Design principles

- Deterministic: the same file always gets the same status. Its output is identical too, with one exception: if a record has no verified timestamp, the validation details note when its signing certificate has expired by today's date.
- Offline: no network access during verification.
- Read-only: input files are never modified.
- No heuristics: no scoring, guessing or AI detection. Only what the cryptography shows.

## Development

```bash
cargo build --release -p verifier-cli
./scripts/bootstrap_fixtures.sh   # writes tampered, truncated and other test images to .local/fixtures/
cargo test --workspace
```

The test images are derived from the signed files in [verifier-core/tests/media](verifier-core/tests/media/README.md).

## Security

Please report vulnerabilities privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

[MIT](LICENSE) © Carlson LLC

calverify is built with open-source libraries under their own licenses. Each release includes their notices in `THIRD_PARTY_LICENSES.html`.
