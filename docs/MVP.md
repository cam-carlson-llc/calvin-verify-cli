# Content Assurance Layer
## MVP Specification (CLI-First)

---

## 1. Purpose

Build an independent, read-only Content Assurance Layer that allows users to:

- Detect whether C2PA provenance metadata is present in an image
- Verify cryptographic integrity and signatures
- Understand what is cryptographically verifiable — and what is not

The system is designed to function as:

"An SSL Labs–style report for content provenance."

The verifier is intentionally neutral and does not make claims about truth, authenticity, or intent of the content itself.

---

## 2. Product Phasing

Phase 1 (MVP): CLI (calverify)
- Command-line interface for deterministic verification
- Primary and only released interface at this stage
- Used for development, testing, and early distribution
- Produces structured, contract-bound output

Phase 2: Web Application
- Public, static web app
- Uses the same verification engine
- Provides a human-readable interface over the same results

Phase 3: Browser Extension
- Reuses the same verification engine
- Adds convenience and distribution
- Does not alter verification logic or trust boundaries

This phasing ensures the verification engine is correct, auditable, and stable
before introducing UI layers or distribution mechanisms.

---

## 3. Non-Goals (Explicit)

The system will not:

- Judge content as “real,” “fake,” or “true”
- Evaluate factual accuracy or editorial quality
- Store, upload, or retain user content
- Onboard creators or issue certificates
- Act as a certification or trust authority
- Perform background or silent scanning of user activity
- Include backend verification, APIs, or databases

---

## 4. Supported Media (MVP Scope)

- JPEG: Yes
- PNG: Yes
- Video: No
- Audio: No
- PDF: No

---

## 5. Supported Provenance Format

- C2PA: Yes
- IPTC: No
- EXIF-only: No
- Platform-specific metadata: No

---

## 6. High-Level Architecture

[ File Input ]
      ↓
[ Parser (Rust) ]
      ↓
[ Verifier (Rust) ]
      ↓
[ Output (CLI / JSON / Human) ]

- All parsing and cryptographic verification occurs locally
- No backend services participate in verification

---

## 7. Input Model (MVP)

CLI Inputs:
- File path
- Directory path (with optional recursion)

Rationale:
- Guarantees access to exact original bytes
- Produces deterministic, defensible results

---

## 8. Verifier Layer (Rust)

Responsibilities:
- Perform deterministic cryptographic verification
- Produce an explainable verification result

Verification Checks:
- Manifest presence
- Hash binding
- Signature verification
- Certificate structure
- Certificate validity (time-based)

---

### Verification Semantics (Important)

Verification results reflect the outcome of C2PA cryptographic validation as performed by the underlying verification engine.

In particular:

- Integrity is defined over the content bindings specified by the manifest, not necessarily the entire file byte stream
- A file may be byte-different from an original version and still verify as `VERIFIED_INTACT`
- Signature validation may succeed even if the signing certificate is not recognized as trusted

These conditions are expected and reflect the scope of cryptographic verification.

The system does not:

- enforce trust policies
- evaluate certificate authority reputation
- determine whether content is authentic, safe, or reliable

---

### Signature Trust

The presence of a valid signature does not imply that the signing certificate is trusted.

Verification may surface conditions such as:

- `signingCredential.untrusted`

This indicates that:

- a signature is present
- the signature structure is valid
- the certificate is not recognized as trusted in the current validation context

Trust evaluation depends on external policy and trust stores, which are not configured or enforced by this system.

---

## 9. Output Model (MVP)

The CLI emits structured output describing:

- verification status
- reason (if applicable)
- manifest data (optional)
- normalized checks

Important:

“Verified” refers only to cryptographic integrity — not truth or accuracy.

UNVERIFIABLE indicates a technical or structural failure during verification.
It does **not** represent a trust decision.

---

## 10. Security & Privacy Principles

- Files never leave the user’s device
- No storage, retention, or tracking
- No network access during verification
- No mutation of input files

---

## 11. Success Criteria

The MVP is successful if:

- Signed images verify correctly
- Tampered images fail verification
- Unsigned images are clearly labeled
- Results are deterministic and consistent
- The verifier can be publicly shared with confidence

---

## 12. Positioning Statement

"We do not decide what to trust.
We show what is cryptographically verifiable."

We report cryptographic conditions, not their implications.
