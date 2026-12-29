use std::io::{Read, Seek};

use c2pa::{Context, Error, Reader, ValidationState};
use serde_json::Value;

use crate::inspection;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum C2paFailure
{
    /// The file only links to a record stored elsewhere, and this verifier never goes online.
    RemoteManifest,
    Unreadable,
}

impl C2paReport
{
    fn unsigned() -> Self
    {
        C2paReport { outcome: C2paOutcome::Unsigned, manifest_json: String::new(), cert_chain: None }
    }
}

pub fn verify_c2pa(mime: &str, stream: impl Read + Seek + Send) -> Result<C2paReport, C2paFailure>
{
    let reader = match Reader::from_context(Context::new()).with_stream(mime, stream)
    {
        Ok(reader) => reader,
        Err(Error::RemoteManifestUrl(_)) => return Err(C2paFailure::RemoteManifest),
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

            return Err(C2paFailure::Unreadable);
        }
    };

    if reader.active_manifest().is_none()
    {
        return Ok(C2paReport::unsigned());
    }

    let report = manifest_report(&reader)?;

    let outcome = match reader.validation_state()
    {
        ValidationState::Trusted => C2paOutcome::ValidatesCryptographically,
        ValidationState::Valid => C2paOutcome::ValidatesWithoutTrustPolicy,
        ValidationState::Invalid if inspection::rejected_only_by_current_date(&report) =>
            C2paOutcome::ValidatesWithoutTrustPolicy,
        ValidationState::Invalid => C2paOutcome::Invalid,
    };

    let cert_chain = reader.active_manifest()
        .and_then(|m| m.signature_info())
        .map(|info| info.cert_chain().to_string())
        .filter(|pem| !pem.is_empty());

    let manifest_json = serde_json::to_string_pretty(&report).map_err(|_| C2paFailure::Unreadable)?;

    Ok(C2paReport { outcome, manifest_json, cert_chain })
}

/// The SDK's report with keys sorted: its own key order changes from run to run.
fn manifest_report(reader: &Reader) -> Result<Value, C2paFailure>
{
    let mut report: Value = serde_json::from_str(&reader.json()).map_err(|_| C2paFailure::Unreadable)?;
    report.sort_all_objects();
    Ok(report)
}
