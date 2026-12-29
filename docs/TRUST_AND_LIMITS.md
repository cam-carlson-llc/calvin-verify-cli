# Trust and Limits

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

In this version:

- Verification results reflect **technical outcomes only**
- No reputations or policies are evaluated, and no list of signers is built in
- The CLI's optional `--trust-list` compares signers with a list the person supplies. The match is reported separately and never changes a result
- A result of `UNVERIFIABLE` indicates a **technical or structural failure** during verification  
  (e.g. corrupted data, malformed provenance, validation error)
- `UNVERIFIABLE` does **not** express a judgment about signer trust or authority

Any trust evaluation is a **separate, additive dimension**. It does not redefine or overload verification outcomes.

---

## 5. Wording

Results describe what the cryptography shows, such as “signature valid” or “record does not match the file”.

They never call content “authentic”, “true”, “real”, “fake” or “trustworthy”, because a signature cannot establish any of those.

---

## 6. Privacy

- Files are read locally and never uploaded.
- Checking a file makes no network requests, in the browser or the CLI.
- The website counts visits and finished runs, never file names, contents or results. See the [privacy policy](https://calverify.com/privacy).
- The CLI collects and sends no usage data.

---

## 7. Role

The verifier is an inspection tool, not a certification service.

---

## 8. Guiding Principle

“We surface cryptographic facts.
We do not arbitrate reality.”
