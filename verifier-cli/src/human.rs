// verifier-cli/src/human.rs

use std::io::Write;

use verifier_core::{VerificationReason, VerificationResult, VerificationStatus};

pub fn write_human_block<W: Write + ?Sized>(
    writer: &mut W,
    path: &str,
    result: &VerificationResult,
) -> Result<(), std::io::Error>
{
    writeln!(writer, "{}", path)?;

    let badge = status_badge(&result.status);
    let line = status_line(&result.status);

    writeln!(writer, "  Status: {}", badge)?;
    writeln!(writer, "  Info:   {}", line)?;

    if let Some(reason_msg) = reason_line(&result.reason)
    {
        writeln!(writer, "  Reason: {}", reason_msg)?;
    }

    writeln!(writer, "  Bytes:  {}", result.byte_length)?;

    if let Some(mt) = &result.media_type
    {
        writeln!(writer, "  Media:  {}", mt)?;
    }

    writeln!(writer)?;
    Ok(())
}

fn status_badge(status: &VerificationStatus) -> &'static str
{
    match status
    {
        VerificationStatus::VerifiedIntact => "Verified intact",
        VerificationStatus::Tampered => "Verification failed",
        VerificationStatus::Unsigned => "No provenance found",
        VerificationStatus::Unverifiable => "Provenance could not be verified",
        VerificationStatus::Unsupported => "Unsupported file",
    }
}

fn status_line(status: &VerificationStatus) -> &'static str
{
    match status
    {
        VerificationStatus::VerifiedIntact =>
            "Cryptographic provenance metadata was found and matches the file bytes.",
        VerificationStatus::Tampered =>
            "Provenance metadata was found, but does not match the file bytes.",
        VerificationStatus::Unsigned =>
            "No cryptographic provenance metadata is present in this file.",
        VerificationStatus::Unverifiable =>
            "Provenance metadata is present, but could not be validated.",
        VerificationStatus::Unsupported =>
            "This file type cannot be evaluated by the verifier.",
    }
}

fn reason_line(reason: &Option<VerificationReason>) -> Option<&'static str>
{
    let r = reason.as_ref()?;

    Some(match r
    {
        VerificationReason::UnsupportedMime => "Unsupported file format.",
        VerificationReason::C2paParseError => "Provenance data could not be parsed.",
        VerificationReason::C2paNoManifest => "No cryptographic provenance metadata is present in this file.",
    })
}
