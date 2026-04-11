# Trust and Limits
## Content Assurance Layer

---

## 1. Core Trust Model

This system verifies cryptographic properties of provenance metadata.

It does NOT:
- Determine whether content is true or false
- Judge authenticity, intent, or accuracy
- Evaluate trustworthiness of creators or publishers

---

## 2. What “Verified” Means

“Verified” means:

- A C2PA manifest is present
- The manifest cryptographically binds to the file bytes
- The signature validates
- The certificate structure is sound

It does NOT mean:
- The content depicts real events
- The content is accurate
- The signer is trustworthy in a social or editorial sense

---

## 3. What the System Refuses to Do

The verifier explicitly refuses to:

- Label content as “real” or “fake”
- Assign trust scores or reputations
- Act as an authority on authenticity
- Make editorial judgments
- Perform enforcement or moderation

---

## 4. Verification vs. Trust (Explicit Boundary)

This system distinguishes **cryptographic verification** from **trust evaluation**.

- **Verification** answers:  
  *Can the provenance metadata be parsed and cryptographically validated against the file bytes?*

- **Trust** would answer (out of scope):  
  *Should the signer, certificate authority, or issuing ecosystem be trusted?*

In the MVP:

- Verification results reflect **technical outcomes only**
- No trust relationships, reputations, allowlists, or policies are evaluated
- A result of `UNVERIFIABLE` indicates a **technical or structural failure** during verification  
  (e.g. corrupted data, malformed provenance, validation error)
- `UNVERIFIABLE` does **not** express a judgment about signer trust or authority

If trust evaluation is introduced in future phases, it will be represented as a **separate, additive dimension** and will not redefine or overload existing verification outcomes.

---

## 5. Language Constraints (UI & Docs)

Allowed language:
- “Cryptographically verified”
- “Signature valid / invalid”
- “Manifest intact / does not match file”

Disallowed language:
- “Authentic”
- “True”
- “Real”
- “Fake”
- “Trustworthy”

---

## 6. Privacy Guarantees

- Files never leave the user’s device
- No uploads or retention
- No analytics tied to file contents
- No fingerprinting or tracking

---

## 7. Legal & Reputational Safety

Design choices intentionally minimize:
- Liability exposure
- Platform friction
- Regulatory ambiguity

The verifier functions as an inspection tool, not a certification service.

---

## 8. Internal Guiding Principle

“We surface cryptographic facts.
We do not arbitrate reality.”
