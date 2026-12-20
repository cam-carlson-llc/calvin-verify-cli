// verifier-core/tests/verification_vectors.rs
use std::path::PathBuf;

use verifier_core::{
    VerificationReason,
    VerificationResult,
    VerificationStatus,
};

fn fixture_path(rel: &str) -> PathBuf
{
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("..");
    p.push(".local");
    p.push("fixtures");
    p.push("c2pa");
    p.push("verification_states");
    p.push(rel);
    p
}

fn assert_schema_version(r: &VerificationResult)
{
    assert_eq!(
        r.schema_version,
        verifier_core::SCHEMA_VERSION,
        "schema_version must match the crate SCHEMA_VERSION constant"
    );
}

fn assert_plumbing_fields_present(r: &VerificationResult)
{
    assert_eq!(r.checks.len(), 1, "MVP must emit exactly one check");
    assert_eq!(r.checks[0].check_type, "c2pa_integrity");

    assert_eq!(
        r.warnings.len(),
        0,
        "MVP warnings must be emitted as an empty array"
    );

    // Schema 1.1: provenance context is read from the active manifest, so it
    // must be absent exactly when no manifest was found.
    if r.manifest_json.is_none()
    {
        assert!(r.signer.is_none(), "signer must be null without a manifest");
        assert!(r.certificates.is_none(), "certificates must be null without a manifest");
        assert!(r.assertions.is_none(), "assertions must be null without a manifest");
    }
    else
    {
        assert!(r.signer.is_some(), "signer must be read from the active manifest");
        assert!(r.assertions.is_some(), "assertions must be read from the active manifest");
    }
}

fn assert_check_result_matches_status(r: &VerificationResult)
{
    assert_eq!(r.checks.len(), 1, "MVP must emit exactly one check");

    let expected = match r.status
    {
        VerificationStatus::VerifiedIntact => verifier_core::CheckResult::Pass,

        VerificationStatus::Tampered
        | VerificationStatus::Unsigned =>
            verifier_core::CheckResult::Fail,

        VerificationStatus::Unverifiable
        | VerificationStatus::Unsupported =>
            verifier_core::CheckResult::Warn,
    };

    assert_eq!(
        r.checks[0].result,
        expected,
        "c2pa_integrity check result must match verifier status"
    );
}

fn read_fixture(rel: &str) -> Vec<u8>
{
    let p = fixture_path(rel);
    std::fs::read(&p).unwrap_or_else(|e|
    {
        panic!("Missing fixture {:?}. Error: {}", p, e);
    })
}

fn run(bytes: &[u8]) -> VerificationResult
{
    verifier_core::verify_image_result(bytes)
}

#[test]
fn verified_intact_vector()
{
    let bytes = read_fixture("verified_intact.jpg");
    let result = run(&bytes);

    assert_schema_version(&result);
    assert_plumbing_fields_present(&result);
    assert_check_result_matches_status(&result);

    assert!(matches!(result.status, VerificationStatus::VerifiedIntact));
    assert!(result.reason.is_none(), "verified images should not include a reason");
    assert!(result.manifest_json.is_some(), "expected manifest_json for verified image");
}

#[test]
fn unsigned_vector()
{
    let bytes = read_fixture("unsigned.jpg");
    let result = run(&bytes);

    assert_schema_version(&result);
    assert_plumbing_fields_present(&result);
    assert_check_result_matches_status(&result);

    assert!(matches!(result.status, VerificationStatus::Unsigned));
    assert!(matches!(result.reason, Some(VerificationReason::C2paNoManifest)));
    assert!(result.manifest_json.is_none(), "unsigned images must not return a manifest");
}

#[test]
fn tampered_vector()
{
    let bytes = read_fixture("tampered.jpg");
    let result = run(&bytes);

    assert_schema_version(&result);
    assert_plumbing_fields_present(&result);
    assert_check_result_matches_status(&result);

    assert!(matches!(result.status, VerificationStatus::Tampered));
    assert!(result.reason.is_none(), "tampered is already explanatory at MVP level");
    assert!(result.manifest_json.is_some(), "tampered images should still expose manifest");
}

#[test]
fn unsupported_vector_non_image()
{
    let bytes = b"this is not an image".to_vec();
    let result = run(&bytes);

    assert_schema_version(&result);
    assert_plumbing_fields_present(&result);
    assert_check_result_matches_status(&result);

    assert!(matches!(result.status, VerificationStatus::Unsupported));
    assert!(matches!(result.reason, Some(VerificationReason::UnsupportedMime)));
    assert!(result.manifest_json.is_none(), "unsupported inputs must not return a manifest");
}

#[test]
fn truncated_vector()
{
    let bytes = read_fixture("truncated.jpg");
    let result = run(&bytes);

    assert_schema_version(&result);
    assert_plumbing_fields_present(&result);
    assert_check_result_matches_status(&result);

    assert!(matches!(result.status, VerificationStatus::Unverifiable));
    assert!(
        matches!(result.reason, Some(VerificationReason::C2paParseError)),
        "truncated inputs must report C2PA_PARSE_ERROR"
    );
    assert!(
        result.manifest_json.is_none(),
        "unverifiable inputs must not expose a manifest"
    );
}


