# Verification Core Output Contract (v1)
## Content Assurance Layer — Read-only, Client-side

**Status:** Binding contract (v1)  
**Applies to:** Verification output returned by the Rust → WASM verifier core and emitted by the CLI.  
**Non-goal:** This contract does not define UI wording, CLI flags, formatting styles, or storage/export behavior.

This verifier surfaces **cryptographic integrity facts only**.  
It does **not** judge truth, authenticity, intent, reputation, or trustworthiness.

---

## 1) Output Record Shape (v1)

The verifier produces **one JSON object per verified file**.

When emitted as JSONL, the CLI MUST print **exactly one record per line**.

### 1.1 Canonical record

```json
{
  "schema_version": "1.0",
  "path": "binary_diff_but_signed.jpg",
  "media_type": "image/jpeg",
  "byte_length": 20107,
  "status": "UNVERIFIABLE",
  "reason": "WASM_INIT_FAILED",
  "manifest_json": null,
  "checks": [
    {
      "type": "c2pa_integrity",
      "result": "warn"
    }
  ],
  "warnings": [],
  "signer": null,
  "certificates": null,
  "assertions": null
}
```

No additional top-level fields are allowed in v1.

---

## 2) Field Definitions

### `schema_version` (required)
- Type: string
- MUST be `"1.0"` for this contract.
- Emitted by the verifier core.

### `path` (required)
- Type: string
- Set by the CLI or UI.
- Represents the resolved file path or filename of the verified input.
- MUST NOT be null.

### `media_type` (required, nullable)
- Type: string or null
- MIME type detected from input bytes.
- For MVP, allowed values:
  - `"image/jpeg"`
  - `"image/png"`
- MUST be `null` if MIME cannot be detected.

### `byte_length` (required)
- Type: integer ≥ 0
- Size of the input file in bytes.

### `status` (required)
- Type: enum string
- Allowed values:
  - `VERIFIED_INTACT`
  - `TAMPERED`
  - `UNSIGNED`
  - `UNVERIFIABLE`
  - `UNSUPPORTED`

### `reason` (required, nullable)
- Type: enum string or null
- Allowed values:
  - `C2PA_NO_MANIFEST`
  - `C2PA_PARSE_ERROR`
  - `UNSUPPORTED_MIME`
  - `WASM_INIT_FAILED` (UI/CLI only)
- MUST be `null` when no reason applies.

### `manifest_json` (required, nullable)
- Type: string or null
- Serialized C2PA manifest JSON.
- MUST be `null` when `--no-manifest` is used or when no manifest exists.

### `checks` (required)
- Type: array of objects
- MUST always be present.
- MVP MUST emit **exactly one** check.

Each check object contains:
- `type` (string): Identifier of the verification check.
  - MVP value: `"c2pa_integrity"`
- `result` (enum string):
  - `pass`
  - `fail`
  - `warn`

Checks are **independent, explicit, and deterministic**.

### `warnings` (required)
- Type: array
- MUST always be present.
- MVP emits an empty array.
- Warnings are informational only and do not override status.

### `signer` (required, nullable)
- Type: object or null
- Reserved for signer metadata.
- MUST be present and `null` in MVP.

### `certificates` (required, nullable)
- Type: object or null
- Reserved for certificate chain and validity window.
- MUST be present and `null` in MVP.

### `assertions` (required, nullable)
- Type: object or null
- Reserved for verbatim C2PA assertions.
- MUST be present and `null` in MVP.

---

## 3) Status Semantics

### VERIFIED_INTACT
A C2PA manifest exists and cryptographic verification succeeds.
- `reason` MUST be `null`
- `checks[0].result` MUST be `pass`

### TAMPERED
A C2PA manifest exists, but cryptographic validation fails.
- `reason` MAY be `null`
- `checks[0].result` MUST be `fail`

### UNSIGNED
No C2PA manifest exists.
- `reason` SHOULD be `C2PA_NO_MANIFEST`
- `checks[0].result` MUST be `fail`

### UNVERIFIABLE
Verification could not complete due to parse or validation error.
- `reason` MUST be `C2PA_PARSE_ERROR`
- `checks[0].result` MUST be `warn`

### UNSUPPORTED
The input format is not supported by the verifier.
- `reason` MUST be `UNSUPPORTED_MIME`
- `checks[0].result` MUST be `warn`

---

## 4) Determinism

For identical input bytes, the verifier MUST emit identical output for all fields except `path`.

---

## 5) Prohibited Output

The verifier MUST NOT emit:
- trust scores, probabilities, or confidence metrics
- editorial judgments such as “real”, “fake”, or “authentic”
- network-derived enrichment
- raw SDK error messages or stack traces
