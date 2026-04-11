// verifier-cli/src/verify.rs

use std::fs;
use std::path::Path;

use verifier_core::VerificationResult;

pub fn verify_one(path: &Path, no_manifest: bool) -> Result<VerificationResult, String>
{
    let bytes = fs::read(path)
        .map_err(|e| format!("{}: failed to read file: {}", path.display(), e))?;

    let mut result = verifier_core::verify_image_result(&bytes);

    if no_manifest
    {
        result.manifest_json = None;
    }

    Ok(result)
}
