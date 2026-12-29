// verifier-core/tests/trust_list.rs

use std::io::Cursor;
use std::path::PathBuf;

use verifier_core::{
    CheckOutcome, PolicyOutcome, TrustList, TrustListError, Validation, VerificationResult, VerificationStatus, verify_media,
};

fn read_media(name: &str) -> Vec<u8>
{
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/media").join(name)).unwrap()
}

fn list(name: &str) -> TrustList
{
    TrustList::from_pem(&read_media(&format!("trust_list/{name}"))).unwrap()
}

fn verify(bytes: &[u8], trust_list: Option<&TrustList>) -> VerificationResult
{
    verify_media(Cursor::new(bytes), trust_list).unwrap()
}

fn validation(result: &VerificationResult) -> &Validation
{
    result.validation.as_ref().unwrap()
}

fn recognition(file: &str, trust_list: Option<&TrustList>) -> PolicyOutcome
{
    validation(&verify(&read_media(file), trust_list)).checks.credential
}

#[test]
fn a_signer_matches_by_its_issuer_or_its_own_certificate()
{
    assert_eq!(recognition("signed.jpg", Some(&list("test-root.pem"))), PolicyOutcome::Recognized);
    assert_eq!(recognition("signed.jpg", Some(&list("test-signer.pem"))), PolicyOutcome::Recognized);
    assert_eq!(recognition("signed.jpg", Some(&list("misissued-root.pem"))), PolicyOutcome::NotAccepted);
}

#[test]
fn only_the_credential_result_depends_on_the_list()
{
    let bytes = read_media("signed.jpg");
    let mut listed = verify(&bytes, Some(&list("test-root.pem")));
    listed.validation.as_mut().unwrap().checks.credential = PolicyOutcome::NotAccepted;

    assert_eq!(listed, verify(&bytes, None));
}

#[test]
fn a_certificate_issued_by_another_signer_is_not_covered()
{
    assert_eq!(recognition("trust_list/misissued.jpg", Some(&list("misissued-root.pem"))), PolicyOutcome::NotAccepted);
}

#[test]
fn a_list_never_changes_the_status()
{
    let trust_list = list("test-root.pem");
    let mut tampered = read_media("signed.jpg");
    tampered.extend(b"changed");

    for (bytes, status) in [
        (read_media("signed.jpg"), VerificationStatus::VerifiedIntact),
        (tampered, VerificationStatus::Tampered),
        (read_media("unsigned.jpg"), VerificationStatus::Unsigned),
        (b"not media".to_vec(), VerificationStatus::Unsupported),
    ]
    {
        assert_eq!(verify(&bytes, None).status, status);
        assert_eq!(verify(&bytes, Some(&trust_list)).status, status);
    }
}

#[test]
fn a_copied_certificate_without_a_valid_signature_is_no_match()
{
    let mut bytes = read_media("signed.jpg");
    let signature = signature_position(&bytes);
    bytes[signature] ^= 1;

    let result = verify(&bytes, Some(&list("test-root.pem")));

    assert_eq!(result.status, VerificationStatus::Tampered);
    assert_eq!(validation(&result).checks.signature, CheckOutcome::Failed);
    assert_eq!(validation(&result).checks.credential, PolicyOutcome::NotAccepted);
}

/// The 64 signature bytes (0x58 0x40 in CBOR) end the c2pa.signature box.
fn signature_position(bytes: &[u8]) -> usize
{
    bytes.windows(2).rposition(|window| window == [0x58, 0x40]).unwrap() + 2
}

#[test]
fn unusable_lists_are_refused()
{
    let error = |pem: &[u8]| TrustList::from_pem(pem).unwrap_err();
    let mut damaged = read_media("trust_list/test-root.pem");
    damaged.extend(b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n");

    assert_eq!(error(b""), TrustListError::NoCertificates);
    assert_eq!(error(b"not a certificate"), TrustListError::NoCertificates);
    assert_eq!(error(&damaged), TrustListError::UnreadableCertificate(2));
}
