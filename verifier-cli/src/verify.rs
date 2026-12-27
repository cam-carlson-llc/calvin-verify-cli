// verifier-cli/src/verify.rs

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use verifier_core::VerificationResult;

use crate::cli::{Cli, STDIN};

/// Verifies one input and drops the fields the user asked to leave out.
/// Derived context is computed before anything is dropped.
pub fn verify_one(path: &Path, cli: &Cli) -> Result<VerificationResult, String>
{
    let bytes = read_input(path).map_err(|e| format!("{}: {}", path.display(), e))?;

    let mut result = verifier_core::verify_image_result(&bytes);

    if cli.no_manifest
    {
        result.manifest_json = None;
    }

    if cli.no_assertions
    {
        result.assertions = None;
    }

    if cli.no_certificates
    {
        result.certificates = None;
    }

    Ok(result)
}

fn read_input(path: &Path) -> io::Result<Vec<u8>>
{
    if path != Path::new(STDIN)
    {
        return fs::read(path);
    }

    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes)?;
    Ok(bytes)
}
