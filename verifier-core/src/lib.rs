// verifier-core/src/lib.rs
use serde::{Deserialize, Serialize};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use wasm_bindgen::prelude::*;

mod c2pa_adapter;
pub mod certificates;
pub mod copy;
pub mod identity;
pub mod inspection;
mod media;
mod source;
mod trust_list;

use source::Source;

pub use certificates::{CertificateInfo, Certificates};
pub use identity::{IdentityClaim, ReportedIdentity};
pub use inspection::{
    CheckOutcome, CheckSummary, EvidenceCategory, EvidenceScope, HistoryAction, HistoryRecord,
    HistoryRelationship, Inspection, PolicyOutcome, SignerInfo, Validation, ValidationEvidence,
};
pub use trust_list::{TrustList, TrustListError};

pub const SCHEMA_VERSION: &str = "1.2";
// -----------------------------------------------------------------------------
// VERIFICATION SEMANTICS (MVP)
// -----------------------------------------------------------------------------
//
// This verifier reports cryptographic integrity only.
//
// - VERIFIED_INTACT:
//     A C2PA manifest was found and validated cryptographically (hashes/signatures).
//     We do NOT evaluate signer reputation or trust policy in MVP.
//     Both "Trusted" and "Valid-but-untrusted" SDK outcomes map here.
//
// - TAMPERED:
//     A C2PA manifest was found, but cryptographic validation failed.
//
// - UNSIGNED:
//     No active C2PA manifest was found.
//
// - UNSUPPORTED:
//     The input format is not supported (MIME not detected as a supported media format).
//
// - UNVERIFIABLE:
//     verification could not complete due to parse/validation error (corrupt/malformed provenance or SDK failure). 
//     No trust semantics.
//
// Schema 1.1 adds structured context read from the SDK's manifest report
// (signer, assertions, identities, validation, history) and the signer's certificate chain.
// These fields never alter status.
//
// Schema 1.2 adds the C2PA_REMOTE_MANIFEST reason. A certificate that has expired by
// today's date never changes status on its own; it stays listed in validation evidence.
//
// A caller may supply a TrustList. It only affects credential recognition, never status.
// -----------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum VerificationStatus
{
    #[serde(rename = "VERIFIED_INTACT")]
    VerifiedIntact,

    #[serde(rename = "TAMPERED")]
    Tampered,

    #[serde(rename = "UNSIGNED")]
    Unsigned,

    #[serde(rename = "UNVERIFIABLE")]
    Unverifiable,

    #[serde(rename = "UNSUPPORTED")]
    Unsupported,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum VerificationReason
{
    #[serde(rename = "UNSUPPORTED_MIME")]
    UnsupportedMime,

    #[serde(rename = "C2PA_PARSE_ERROR")]
    C2paParseError,

    #[serde(rename = "C2PA_REMOTE_MANIFEST")]
    C2paRemoteManifest,

    #[serde(rename = "C2PA_NO_MANIFEST")]
    C2paNoManifest,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum CheckResult
{
    #[serde(rename = "pass")]
    Pass,

    #[serde(rename = "fail")]
    Fail,

    #[serde(rename = "warn")]
    Warn,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct VerificationCheck
{
    #[serde(rename = "type")]
    pub check_type: String,

    pub result: CheckResult,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct VerificationWarning
{
    #[serde(rename = "type")]
    pub warning_type: String,

    pub message: String,
}

/// Verifies a file without loading it into memory, so large videos are fine.
/// An error means the file couldn't be read, so there is no result to report.
pub fn verify_media(
    stream: impl Read + Seek + Send,
    trust_list: Option<&TrustList>,
) -> io::Result<VerificationResult>
{
    let mut source = Source::new(stream);

    let byte_length = source.seek(SeekFrom::End(0))?;
    source.rewind()?;
    let mut start = Vec::new();
    source.by_ref().take(media::DETECTION_BYTES).read_to_end(&mut start)?;
    source.rewind()?;

    let result = verify_source(media::detect_mime(&start), byte_length, &mut source, trust_list);

    match source.into_error()
    {
        Some(error) => Err(error),
        None => Ok(result),
    }
}

fn verify_source(
    media_type: Option<&'static str>,
    byte_length: u64,
    source: &mut (impl Read + Seek + Send),
    trust_list: Option<&TrustList>,
) -> VerificationResult
{

    let (status, reason, manifest_json, check_result, cert_chain) = match media_type
    {
        Some(mime) =>
        {
            match c2pa_adapter::verify_c2pa(mime, source)
            {
                Ok(c2pa_adapter::C2paReport { outcome, manifest_json, cert_chain }) =>
                {
                    let status = match outcome
                    {
                        c2pa_adapter::C2paOutcome::Unsigned =>
                            VerificationStatus::Unsigned,

                        c2pa_adapter::C2paOutcome::Invalid =>
                            VerificationStatus::Tampered,

                        c2pa_adapter::C2paOutcome::ValidatesCryptographically
                        | c2pa_adapter::C2paOutcome::ValidatesWithoutTrustPolicy =>
                            VerificationStatus::VerifiedIntact,
                    };

                    let reason = match outcome
                    {
                        c2pa_adapter::C2paOutcome::Unsigned =>
                            Some(VerificationReason::C2paNoManifest),
                        _ => None,
                    };

                    let manifest_json = match outcome
                    {
                        c2pa_adapter::C2paOutcome::Unsigned => None,
                        _ => Some(manifest_json),
                    };

                    let check_result = match outcome
                    {
                        c2pa_adapter::C2paOutcome::ValidatesCryptographically
                        | c2pa_adapter::C2paOutcome::ValidatesWithoutTrustPolicy =>
                            CheckResult::Pass,

                        c2pa_adapter::C2paOutcome::Invalid =>
                            CheckResult::Fail,

                        c2pa_adapter::C2paOutcome::Unsigned =>
                            CheckResult::Fail,
                    };

                    (status, reason, manifest_json, check_result, cert_chain)
                }

                Err(failure) =>
                {
                    let reason = match failure
                    {
                        c2pa_adapter::C2paFailure::RemoteManifest => VerificationReason::C2paRemoteManifest,
                        c2pa_adapter::C2paFailure::Unreadable => VerificationReason::C2paParseError,
                    };

                    (
                        VerificationStatus::Unverifiable,
                        Some(reason),
                        None,
                        CheckResult::Warn,
                        None
                    )
                }
            }
        }
        None =>
        {
            (
                VerificationStatus::Unsupported,
                Some(VerificationReason::UnsupportedMime),
                None,
                CheckResult::Warn,
                None
            )
        }
    };

    let mut inspection = manifest_json.as_deref()
        .map(inspection::inspect_manifest_json)
        .unwrap_or_default();

    if let (Some(list), Some(chain), Some(validation)) = (trust_list, &cert_chain, &mut inspection.validation)
    {
        // Anyone can attach someone else's certificate, so a match needs a valid signature.
        if validation.checks.signature == CheckOutcome::Passed && list.covers(chain)
        {
            validation.checks.credential = PolicyOutcome::Recognized;
        }
    }

    VerificationResult
    {
        schema_version: SCHEMA_VERSION.to_string(),
        media_type: media_type.map(str::to_string),

        status,
        reason,
        byte_length,
        manifest_json,

        checks: vec![
            VerificationCheck
            {
                check_type: "c2pa_integrity".to_string(),
                result: check_result,
            }
        ],
        warnings: vec![],

        signer: inspection.signer,
        certificates: cert_chain.as_deref().and_then(certificates::certificate_chain),
        assertions: inspection.assertions,
        identities: inspection.identities,
        validation: inspection.validation,
        history: inspection.history,
    }
}

pub fn verify_image_json(bytes: &[u8]) -> String
{
    let result = verify_image_result(bytes);

    serde_json::to_string_pretty(&result)
        .expect("Failed to serialize VerificationResult to JSON")
}

#[wasm_bindgen]
pub fn verify_image(bytes: &[u8]) -> JsValue
{
    to_js(&verify_image_result(bytes))
}

/// Derive schema 1.1 context from a stored manifest report.
#[wasm_bindgen]
pub fn inspect_manifest(manifest_json: &str) -> JsValue
{
    to_js(&inspection::inspect_manifest_json(manifest_json))
}

// JSON-compatible: None becomes null and maps become plain objects, matching the CLI's JSON.
fn to_js<T: Serialize>(value: &T) -> JsValue
{
    value.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .expect("Failed to serialize verifier output to JsValue")
}

pub fn verify_image_result(bytes: &[u8]) -> VerificationResult
{
    verify_media(Cursor::new(bytes), None).expect("reading from memory cannot fail")
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct VerificationResult
{
    pub schema_version: String,
    pub media_type: Option<String>,

    pub status: VerificationStatus,
    pub reason: Option<VerificationReason>,
    pub byte_length: u64,
    pub manifest_json: Option<String>,

    pub checks: Vec<VerificationCheck>,
    pub warnings: Vec<VerificationWarning>,

    pub signer: Option<SignerInfo>,
    pub certificates: Option<Certificates>,
    pub assertions: Option<Vec<serde_json::Value>>,
    pub identities: Vec<IdentityClaim>,

    pub validation: Option<Validation>,
    pub history: Vec<HistoryRecord>,
}

#[cfg(test)]
mod tests
{
    use super::*;

    fn read_fixture(rel: &str) -> Vec<u8>
    {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(rel);

        std::fs::read(&path)
            .unwrap_or_else(|e| panic!("failed to read fixture '{}': {}", path.display(), e))
    }

    fn stable_json(r: VerificationResult) -> String
    {
        serde_json::to_string(&r)
            .expect("failed to serialize VerificationResult")
    }

    fn assert_deterministic(bytes: &[u8], iterations: usize)
    {
        let first = stable_json(verify_image_result(bytes));

        for _ in 0..iterations
        {
            let next = stable_json(verify_image_result(bytes));
            assert_eq!(first, next);
        }
    }

    #[test]
    fn deterministic_unsigned()
    {
        let bytes = read_fixture(".local/fixtures/batch_sets/nested/level1/unsigned.jpg");
        assert_deterministic(&bytes, 50);
    }

    #[test]
    fn deterministic_tampered()
    {
        let bytes = read_fixture(".local/fixtures/batch_sets/nested/level1/tampered.jpg");
        assert_deterministic(&bytes, 50);
    }

    #[test]
    fn deterministic_verified_with_manifest()
    {
        let bytes = read_fixture(".local/fixtures/c2pa/verification_states/verified_intact.jpg");
        assert_deterministic(&bytes, 10);
    }

    #[test]
    fn manifest_report_keys_are_sorted()
    {
        let bytes = read_fixture(".local/fixtures/c2pa/verification_states/verified_intact.jpg");
        let manifest_json = verify_image_result(&bytes).manifest_json.unwrap();

        let mut sorted: serde_json::Value = serde_json::from_str(&manifest_json).unwrap();
        sorted.sort_all_objects();
        assert_eq!(manifest_json, serde_json::to_string_pretty(&sorted).unwrap());
    }

    #[test]
    fn deterministic_unverifiable()
    {
        let bytes = read_fixture(".local/fixtures/batch_sets/nested/level1/level2/binary_diff_but_signed.jpg");
        assert_deterministic(&bytes, 50);
    }
}
