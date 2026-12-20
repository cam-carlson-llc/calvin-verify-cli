# calverify

[![CI](https://github.com/cam-carlson-llc/calvin-verify-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/cam-carlson-llc/calvin-verify-cli/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/cam-carlson-llc/calvin-verify-cli)](https://github.com/cam-carlson-llc/calvin-verify-cli/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

`calverify` checks the [C2PA](https://c2pa.org) Content Credentials embedded in media files and reports whether the signed record still matches the file. It runs offline, never modifies your files, and produces the same output for the same input every time.

It is built for batch scanning, scripts and CI pipelines. A browser version that runs the same engine is at [calverify.com](https://calverify.com).

```console
$ calverify photo.jpg --format human
photo.jpg
  Status:  Validation failed
  Info:    The signed record didn't pass the check. This doesn't tell you what changed, or why.
  ...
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

Every binary ships with a `.sha256` checksum file and a signed [build provenance attestation](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations) from GitHub Actions. To check a download on macOS or Linux:

```bash
shasum -a 256 -c calverify-vX.Y.Z-aarch64-apple-darwin.sha256
chmod +x calverify-vX.Y.Z-aarch64-apple-darwin
mv calverify-vX.Y.Z-aarch64-apple-darwin /usr/local/bin/calverify
```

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
calverify [OPTIONS] <INPUT>
```

`<INPUT>` is a file or a directory.

```bash
# One file, readable output
calverify photo.jpg --format human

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
| `--glob <PATTERNS>` | Comma-separated glob patterns, for example `'*.jpg,**/*.png'`. |
| `--format <FORMAT>` | `json-pretty` (default), `json`, `jsonl` or `human`. `human` is for reading, not parsing. |
| `--no-manifest` | Leave out `manifest_json`. |
| `--no-assertions` | Leave out `assertions`. |
| `--no-certificates` | Leave out the signer's certificate chain. |
| `-o`, `--out [PATH]` | Write the report to a file. With no value, writes `calverify-results.<ext>` in the current directory, numbering it if the name is taken. A `PATH` ending in `/` is a directory. An existing file is never overwritten. |
| `--sort-to <DIR>` | Copy each input file into `verified_intact/`, `tampered/`, `unsigned/`, `unverifiable/` or `unsupported/` under `DIR`. Originals are never moved or changed. |
| `-V`, `--version` | Print the version. |

### Supported files

JPEG, PNG, WebP, GIF, TIFF, WAV and PDF. Other files in a directory are skipped.

## Statuses

| Status | Meaning |
| --- | --- |
| `VERIFIED_INTACT` | A C2PA record is present and its integrity checks pass for this file. |
| `TAMPERED` | A C2PA record is present but the file no longer matches it, or its signature fails. |
| `UNSIGNED` | No C2PA record was found. |
| `UNVERIFIABLE` | A record was found but could not be evaluated, for example because it is damaged. |
| `UNSUPPORTED` | The file type is not supported. |

`VERIFIED_INTACT` describes the bytes the record covers. It does not promise that no byte in the file has changed, and it does not mean the signer is recognized: an untrusted signing certificate is reported in the validation details (for example `signingCredential.untrusted`) but does not change the status.

## Output

JSON output is a stable, versioned contract. `json` and `json-pretty` print an array of records, `jsonl` prints one record per line.

```json
{
  "schema_version": "1.1",
  "path": "photo.jpg",
  "media_type": "image/jpeg",
  "byte_length": 1325271,
  "status": "TAMPERED",
  "reason": null,
  "manifest_json": "…",
  "checks": [{ "type": "c2pa_integrity", "result": "fail" }],
  "warnings": [],
  "signer": { "…": "…" },
  "certificates": [ "…" ],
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
| `64` | Invalid arguments (unknown option, missing input, invalid `--glob`) |
| `66` | Input doesn't exist, a file couldn't be read, or no files matched |
| `73` | The report or `--sort-to` directory couldn't be created, or `--out` names an existing file |
| `74` | Writing the report or copying a file failed partway through |

Tool error values follow BSD `sysexits.h`, so they never overlap with a result.

## Design principles

- Deterministic: identical input bytes always produce identical output.
- Offline: no network access during verification.
- Read-only: input files are never modified.
- No heuristics: no scoring, guessing or AI detection. Only what the cryptography shows.

## Development

```bash
cargo build --release -p verifier-cli
./scripts/bootstrap_fixtures.sh   # generates signed test images; needs Node.js and network access
cargo test --workspace
```

The test fixtures are created with the [C2PA test image service](https://www.npmjs.com/package/c2pa-test-image-service) and written to `.local/fixtures/`.

## Security

Please report vulnerabilities privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

[MIT](LICENSE) © Carlson LLC
