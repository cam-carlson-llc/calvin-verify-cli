# CAL Verify CLI

`calverify` is a command-line tool for verifying **C2PA cryptographic integrity** on individual files or directories.

It is implemented in Rust and designed for:

- batch scanning
- scripting
- CI environments

The CLI is the **primary and only released interface**.

Supported report formats are:

- `json-pretty`
- `json`
- `jsonl`
- `human`

## Why calverify?

Most C2PA tools expose raw verification output.

calverify provides:

- a stable, contract-bound output schema
- normalized verification statuses
- deterministic behavior across runs
- batch processing and automation support
- explicit separation of integrity vs trust

It is designed for use in pipelines, CI systems, and large-scale verification workflows.

## Repository Structure

- `verifier-cli/` — command-line interface (primary released component)
- `verifier-core/` — verification engine used by the CLI
- `scripts/` — local fixture/bootstrap helpers used for development and testing

> Note: Additional interfaces may be developed in the future, but are not part of this release.

## Installation

### Run locally

```bash
cargo run -p verifier-cli --bin calverify -- --help
cargo run -p verifier-cli --bin calverify -- <input>
```

### Install to PATH

```bash
cargo install --path verifier-cli --bin calverify --force
```

Installs to:

```text
~/.cargo/bin/calverify
```

Ensure `~/.cargo/bin` is included in your `PATH`.

## Usage

```text
calverify [OPTIONS] <INPUT>
```

`<INPUT>` may be a file or a directory.

## Options

- `-R`, `--recursive`  
  Recurse into subdirectories when input is a directory.

- `--glob <PATTERNS>`  
  Comma-separated glob patterns applied to supported image candidates.  
  Examples:
  - `"*.jpg"`
  - `"**/*.{jpg,jpeg,png}"`
  - `"*.jpg,**/*.png"`

- `--no-manifest`  
  Strip `manifest_json` from output.

- `--format json-pretty | json | jsonl | human`  
  Output format. Default: `json-pretty`

- `-o`, `--out [PATH]`  
  Write report output to a file instead of stdout.

  Behavior:
  - if omitted, output is written to stdout
  - if passed with no value, a default report is created in the current directory
  - if `PATH` ends with `/`, it is treated as a directory
  - otherwise `PATH` is treated as a filename or filename stem

  Default report names use the format:
  - `calverify-results.json`
  - `calverify-results.jsonl`
  - `calverify-results.txt`

  If a default report name already exists, the CLI auto-increments:
  - `calverify-results-1.json`
  - `calverify-results-2.json`
  - etc.

  If you provide an explicit filename and that file already exists, the CLI refuses to overwrite it.

- `--sort-to <DIR>`  
  Copy input files into status-based folders under the specified directory.

  Behavior:
  - creates the directory if it does not exist
  - copies files, does not move them
  - preserves original bytes
  - status folders are:

```text
<DIR>/
  verified_intact/
  tampered/
  unsigned/
  unverifiable/
  unsupported/
```

## Examples

### Verify a single file

```bash
calverify .local/fixtures/c2pa/verification_states/verified_intact.jpg
```

### Verify a single file without returning `manifest_json`

```bash
calverify .local/fixtures/c2pa/verification_states/verified_intact.jpg --no-manifest
```

### Verify a directory recursively

```bash
calverify .local/fixtures/c2pa/verification_states/ --recursive
```

### Emit JSONL

```bash
calverify .local/fixtures/c2pa/verification_states/ --recursive --format jsonl
```

### Write a default report file in the current directory

```bash
calverify .local/fixtures/c2pa/verification_states/ --out
```

### Write report output into a directory

```bash
calverify .local/fixtures/c2pa/verification_states/ --format jsonl --out ./reports/
```

### Write to an explicit filename stem

```bash
calverify .local/fixtures/c2pa/verification_states/ --format jsonl --out ./reports/run-01
```

### Sort files by status

```bash
calverify .local/fixtures/c2pa/verification_states/ --recursive --sort-to ./classified
```

### Sort files and also write a report

```bash
calverify .local/fixtures/c2pa/verification_states/ --recursive --format jsonl --sort-to ./classified --out ./classified/
```

## Output Schema (v1)

Each verification result is emitted as a JSON object.

```json
{
  "schema_version": "1.0",
  "path": "string",
  "media_type": "string | null",
  "byte_length": "number",
  "status": "VERIFIED_INTACT | TAMPERED | UNSIGNED | UNVERIFIABLE | UNSUPPORTED",
  "reason": "string | null",
  "manifest_json": "string | null",
  "checks": [
    {
      "type": "c2pa_integrity",
      "result": "pass | fail | warn"
    }
  ],
  "warnings": [],
  "signer": null,
  "certificates": null,
  "assertions": null
}
```

Notes:

- `checks`, `warnings`, and signer-related fields are always present
- in MVP, exactly one check (`c2pa_integrity`) is emitted
- `warnings` is emitted as an empty array in MVP
- signer, certificate, and assertion fields are reserved and `null`

Output formats:

- `json` / `json-pretty` → array of objects
- `jsonl` → one object per line
- `human` → readable text blocks

The output schema is a binding contract. See `docs/OUTPUT_CONTRACT.md` for full normative definitions.

## Exit Codes

### Format

- Single file: `X`
- Batch: `XY`

#### X — Severity

- `0` — no integrity failures (`VERIFIED_INTACT` / `UNSIGNED` only)
- `1` — could not fully evaluate (`UNVERIFIABLE` / `UNSUPPORTED` present, no tampered)
- `2` — integrity failure (`TAMPERED` present)

#### Y — Composition

- `0` — uniform
- `1` — mixed
- `2` — empty / no matches
- `3` — partial processing errors

### Runtime / Tool Errors

- `30` — runtime error (serialization, write failure, etc.)
- `32` — no matching files found

## Supported Media

Current CLI input support is limited to:

- JPEG
- PNG

Unsupported file types are not processed as input candidates by the CLI.

## Test Fixtures

Fixture generation is handled by scripts in the project root.

### Recommended one-step bootstrap

```bash
./scripts/bootstrap_fixtures.sh
```

This script:

1. ensures the local TIS install exists by calling `scripts/tis_bootstrap.sh`
2. starts the local C2PA Test Image Service on `localhost:1337`
3. creates verification-state vectors via `scripts/make_verification_vectors.sh`
4. creates batch sets via `scripts/make_batch_sets.sh`

Fixtures are written under:

```text
.local/fixtures/
```

Verification-state vectors are created under:

```text
.local/fixtures/c2pa/verification_states/
```

Batch sets are created under:

```text
.local/fixtures/batch_sets/
```

### Useful fixture scripts

- `scripts/tis_bootstrap.sh` — initializes a local `.local/tis` workspace and installs `c2pa-test-image-service`
- `scripts/tis_run_ephemeral.sh` — starts TIS temporarily, runs a command, then shuts TIS down
- `scripts/make_verification_vectors.sh` — creates individual fixture states like verified, tampered, unsigned, truncated, and unsupported
- `scripts/make_batch_sets.sh` — assembles grouped fixture directories for recursive and batch testing
- `scripts/run_batch_verify.sh` — helper for running batch verification against the fixture set from the repo

Example verification-state fixtures include:

- `verified_intact.jpg`
- `tampered.jpg`
- `unsigned.jpg`
- `unverifiable.jpg`
- `truncated.jpg`
- `header_only.jpg`
- `binary_diff_but_signed.jpg` (or `corrupt.jpg`)
- `unsupported.txt`

## Testing

Run the CLI test suite from the project root:

```bash
cargo test -p verifier-cli
```

Build a release binary:

```bash
cargo build -p verifier-cli --bin calverify --release
```

## Trust & Limits

This tool verifies **cryptographic provenance metadata only**.

It does not determine whether content is:

- true
- accurate
- authentic
- trustworthy

Unsigned or unverifiable media is treated as **unknown**, not suspicious.

For full constraints and guarantees, see:

- `docs/TRUST_AND_LIMITS.md`
- `docs/OUTPUT_CONTRACT.md`
- `docs/MVP.md`

### On Byte Differences and Integrity

`VERIFIED_INTACT` means that the C2PA manifest and its associated integrity checks
validate successfully for the current file.

This does **not** mean that the file is identical to some original byte-for-byte version.

In particular:

- C2PA integrity is defined over specific content bindings (such as hashed regions),
  not necessarily the entire file byte stream.
- Some byte-level modifications may occur outside of what is bound by the manifest.
- In these cases, a file may be byte-different and still return `VERIFIED_INTACT`.

Example:

A file that has been modified in a way that does not invalidate the manifest’s
data hash or signature may still be reported as:

```bash
status: VERIFIED_INTACT
```
un
This is expected behavior.

### Important

This tool reports **cryptographic validation results**, not general file equivalence.

- `VERIFIED_INTACT` means the manifest validates
- it does not guarantee that no bytes have changed
- it does not imply the content is trustworthy or unaltered in all respects

### On Signature Trust

Some files may include a valid C2PA signature that is not associated with a trusted certificate chain.

In these cases, the underlying validation may include conditions such as:

- `signingCredential.untrusted`

This indicates that:

- a signature is present
- the signature structure is valid
- the signing certificate is not recognized as trusted in the current validation context

This tool does not perform trust policy evaluation.

It reports validation results as provided by the underlying C2PA verification process.

## Design Principles

- deterministic verification
- no network access during verification
- no mutation of input files
- no heuristic or probabilistic analysis

Identical input bytes will always produce identical output.

## Guiding Principle

We surface cryptographic facts.  
We do not arbitrate reality.

## Verify Download

After downloading the binary:

```bash
shasum -a 256 calverify-v0.1.0-x86_64-unknown-linux-gnu
```

Compare the output with the published checksum in the release.

If they match, the binary is intact.

## 🧠 What users actually do

User flow:

```bash
curl -L -O <binary>
curl -L -O <checksum>

shasum -a 256 -c calverify-v0.1.0-x86_64-unknown-linux-gnu.sha256
```

Output:
```bash
OK
```