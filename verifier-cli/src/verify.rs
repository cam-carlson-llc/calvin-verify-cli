// verifier-cli/src/verify.rs

use std::fs;
use std::path::Path;

use verifier_core::VerificationResult;

/// Output fields the user asked to omit; derived context is computed before stripping.
pub struct Strip
{
    pub manifest: bool,
    pub assertions: bool,
    pub certificates: bool,
}

pub fn verify_one(path: &Path, strip: &Strip) -> Result<VerificationResult, String>
{
    let bytes = fs::read(path)
        .map_err(|e| format!("{}: failed to read file: {}", path.display(), e))?;

    let mut result = verifier_core::verify_image_result(&bytes);

    if strip.manifest
    {
        result.manifest_json = None;
    }

    if strip.assertions
    {
        result.assertions = None;
    }

    if strip.certificates
    {
        result.certificates = None;
    }

    Ok(result)
}
