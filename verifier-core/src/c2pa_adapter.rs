use std::io::Cursor;

use c2pa::{Reader, ValidationState};

#[derive(Debug, Clone)]
pub enum C2paOutcome
{
    Unsigned,
    ValidatesCryptographically,
    ValidatesWithoutTrustPolicy,
    Invalid,
}

#[derive(Debug, Clone)]
pub struct C2paReport
{
    pub outcome: C2paOutcome,
    pub manifest_json: String,

    /// Active signer's certificate chain (PEM), which the SDK omits from its JSON report.
    pub cert_chain: Option<String>,
}

impl C2paReport
{
    fn unsigned() -> Self
    {
        C2paReport { outcome: C2paOutcome::Unsigned, manifest_json: String::new(), cert_chain: None }
    }
}

pub fn verify_c2pa_bytes(mime: &str, bytes: &[u8]) -> Result<C2paReport, String>
{
    let stream = Cursor::new(bytes);

    let reader = match Reader::from_stream(mime, stream)
    {
        Ok(reader) => reader,
        Err(e) =>
        {
            // In some c2pa-rs versions, assets with no C2PA/JUMBF data can fail during Reader creation.
            // Those should classify as UNSIGNED (no provenance), not UNVERIFIABLE.
            let msg = e.to_string().to_lowercase();

            // Conservative: only treat as UNSIGNED when the error strongly indicates "no manifest / no jumbf".
            // If you paste the exact error string you're seeing, we can tighten this to specific phrases/variants.
            let is_unsigned =
                msg.contains("jumbf") && (msg.contains("not found") || msg.contains("missing") || msg.contains("no "))
                || msg.contains("no manifest")
                || msg.contains("active manifest") && msg.contains("none")
                || msg.contains("manifest") && msg.contains("not found")
                || msg.contains("c2pa") && msg.contains("not found");

            if is_unsigned
            {
                return Ok(C2paReport::unsigned());
            }

            return Err("C2PA_PARSE_ERROR".to_string());
        }
    };

    if reader.active_manifest().is_none()
    {
        return Ok(C2paReport::unsigned());
    }

    let state = reader.validation_state();

    let outcome = match state
    {
        ValidationState::Trusted => C2paOutcome::ValidatesCryptographically,
        ValidationState::Valid => C2paOutcome::ValidatesWithoutTrustPolicy,
        ValidationState::Invalid => C2paOutcome::Invalid,
    };

    let cert_chain = reader.active_manifest()
        .and_then(|m| m.signature_info())
        .map(|info| info.cert_chain().to_string())
        .filter(|pem| !pem.is_empty());

    Ok(C2paReport { outcome, manifest_json: reader.json(), cert_chain })
}
