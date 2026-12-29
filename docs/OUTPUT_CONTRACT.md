# Output Contract (v1.2)

**Status:** Binding contract (v1.2; additive over v1.1 and v1.0)  
**Applies to:** Every verification record `calverify` emits as JSON, and the same records produced by the web verifier at calverify.com.  
**Non-goal:** This contract does not define UI wording, CLI flags, formatting styles, or storage/export behavior.

This verifier surfaces **cryptographic integrity facts only**.  
It does **not** judge truth, authenticity, intent, reputation, or trustworthiness.

---

## 1) Output Record Shape (v1.2)

The verifier produces **one JSON object per verified file**.

When emitted as JSONL, the CLI MUST print **exactly one record per line**.

### 1.1 Canonical record

```json
{
  "schema_version": "1.2",
  "path": "damaged.jpg",
  "media_type": "image/jpeg",
  "byte_length": 2010,
  "status": "UNVERIFIABLE",
  "reason": "C2PA_PARSE_ERROR",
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
  "assertions": null,
  "identities": [],
  "validation": null,
  "history": []
}
```

No additional top-level fields are allowed in v1.2.

v1.2 is additive: it adds the `C2PA_REMOTE_MANIFEST` reason. Every v1.1 field keeps its meaning.

v1.1 is additive: every v1.0 field keeps its meaning and status semantics.
It populates `signer`, `certificates`, and `assertions`, and adds `identities`,
`validation`, and `history`.
These fields are read from the SDK's decoded manifest report by the verifier
core. They are reported values, never conclusions drawn by this verifier, and
they never change `status`, `reason`, or `checks`.

---

## 2) Field Definitions

### `schema_version` (required)
- Type: string
- MUST be `"1.2"` for this contract.
- Emitted by the verifier core.

### `path` (required)
- Type: string
- Set by the CLI or UI.
- Represents the resolved file path or filename of the verified input.
- MUST NOT be null.

### `media_type` (required, nullable)
- Type: string or null
- MIME type detected from input bytes.
- Supported detected values:
  - `"image/jpeg"`
  - `"image/png"`
  - `"image/webp"`
  - `"image/gif"`
  - `"image/tiff"`
  - `"image/heic"`
  - `"image/heif"`
  - `"image/avif"`
  - `"video/mp4"`
  - `"video/quicktime"`
  - `"audio/mp4"`
  - `"audio/wav"`
  - `"application/pdf"`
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
  - `C2PA_REMOTE_MANIFEST`: the file only links to a record stored online, which was not fetched
  - `UNSUPPORTED_MIME`
  - `WASM_INIT_FAILED` (UI/CLI only)
- MUST be `null` when no reason applies.

### `manifest_json` (required, nullable)
- Type: string or null
- Serialized C2PA manifest JSON, with object keys sorted.
- MUST be `null` when `--no-manifest` is used or when no manifest exists.

### `checks` (required)
- Type: array of objects
- MUST always be present.
- v1.2 MUST emit **exactly one** check.

Each check object contains:
- `type` (string): Identifier of the verification check.
  - v1.2 value: `"c2pa_integrity"`
- `result` (enum string):
  - `pass`
  - `fail`
  - `warn`

Checks are **independent, explicit, and deterministic**.

### `warnings` (required)
- Type: array
- MUST always be present.
- v1.2 emits an empty array.
- Warnings are informational only and do not override status.

### `signer` (required, nullable)
- Type: object or null
- The active manifest's `signature_info` as reported by the SDK, using its
  field names: `common_name`, `issuer`, `cert_serial_number`, `time`, `alg`.
  Each field is a string or `null` when not supplied.
- MUST be `null` when there is no active manifest or no signature info.
- A signing credential is not proof of authorship. `time` is the reported
  signing time, not a validated timestamp or capture time.

### `certificates` (required, nullable)
- Type: object or null
- `chain`: the active signer's certificate chain as supplied with the signature,
  signing certificate first. Each entry: `subject`, `issuer` (distinguished
  names), `common_name`, `organization`, `issuer_common_name` (attributes read
  from those names, or null), `serial_number` (decimal), `not_before`, `not_after` (RFC 3339 UTC),
  and `is_ca` (boolean).
- MUST be `null` when no chain is supplied or decodable, or when
  `--no-certificates` is used.
- Dates are each certificate's stated validity period. They are not a validity
  or trust result; validator acceptance is reported in `validation.credential`.

### `assertions` (required, nullable)
- Type: array or null
- The active manifest's assertions, verbatim as reported by the SDK.
- MUST be `null` when there is no active manifest or when `--no-assertions` is used.
- A signed assertion is not necessarily a true assertion.

### `identities` (required)
- Type: array; empty when the active manifest has no `cawg.identity` assertions.
- CAWG identity assertions from the active manifest, **decoded but never
  validated**. The verifier performs no network lookup, so linked-account claims
  (for example `did:web` identity services) cannot be confirmed.
- Each claim: `label`, `sig_type`; for identity claims aggregation, `issuer`
  (the identity service, verbatim), `valid_from`, and `identities` (`type`,
  `name`, `username`, `uri`, `method`, `provider_id`, `provider_name`,
  `verified_at`: the time the service says it verified the account); for X.509
  identity, `certificate` (same shape as a `certificates.chain` entry).
- Undecodable claims remain listed with null/empty fields; nothing is inferred.
- A named identity does not establish who captured or created the image, and
  identities never change `status`.

### `validation` (required, nullable)
- Type: object or null
- MUST be `null` when no manifest report is available.
- Check fields, established only from explicit SDK codes scoped to the active
  record. A check without a code is `not_reported`; it is never inferred from
  `status`.
  - `binding`, `signature`, `timestamp`: `passed` | `failed` | `mixed` | `not_reported`
  - `credential`, `timestamp_authority`: `recognized` | `not_accepted` | `mixed` | `not_reported`
    (validator-policy recognition; not creator reputation or content accuracy)
  - `credential` is `recognized` only when the CLI was given `--trust-list` and the signer's
    certificate is on that list or was issued by a CA certificate on it, and `signature` is
    `passed`. The record does not name the list.
  - The list affects no other field. `evidence` and `manifest_json` can still contain
    `signingCredential.untrusted`, because the SDK does not see the list.
- `evidence`: array of SDK validation entries, de-duplicated, in reported order:
  - `code` (string), `location` (string or null), `explanation` (string or null)
  - `category`: `success` | `informational` | `failure` | `unspecified`
  - `scope`: `active` | `ingredient` | `unscoped`

### `history` (required)
- Type: array; empty when no manifest report or active manifest is available.
- Records reached by following explicit ingredient references from the active
  manifest. Order is traversal order, not a chronology of events.
- Each record: `id`, `relationship` (`current` | `previous` | `source`),
  `available` (false when a referenced record is absent), `title`, `signer`,
  `issuer`, `signing_time`, `recording_tool` (strings or null), `actions`
  (`code`, `when`, `tool`, `actors`), and `validation` with the five check
  fields scoped to that record only.
- Absent fields remain `null`; no creator, capture event, time, or device is inferred.

### `--no-manifest`, `--no-assertions`, and `--no-certificates`
Each flag strips only its field (`manifest_json`, `assertions`, `certificates`).
The flags are independent. Other context is derived before stripping and
remains present.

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
- `reason` MUST be `C2PA_PARSE_ERROR` or `C2PA_REMOTE_MANIFEST`
- `checks[0].result` MUST be `warn`

### UNSUPPORTED
The input format is not supported by the verifier.
- `reason` MUST be `UNSUPPORTED_MIME`
- `checks[0].result` MUST be `warn`

---

## 4) Determinism

For identical input bytes and the same trust list, if any, the verifier MUST emit identical output for all fields except `path`.

One exception: when a record has no timestamp from a time service the SDK recognizes, the
SDK compares its signing certificate's validity dates to the current date. A certificate
outside those dates adds `signingCredential.expired` to `validation.evidence` and
`manifest_json`. This finding MUST NOT change `status` or `checks` on its own.

---

## 5) Prohibited Output

The verifier MUST NOT emit:
- trust scores, probabilities, or confidence metrics
- editorial judgments such as “real”, “fake”, or “authentic”
- network-derived enrichment
- raw SDK error messages or stack traces

`validation.evidence[].explanation` is the SDK's validation-status text for a
reported code. It is not an error message from a failed verification run;
parse and SDK failures still map only to `C2PA_PARSE_ERROR`.
