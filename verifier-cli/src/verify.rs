// verifier-cli/src/verify.rs

use std::fs::File;
use std::io::{self, BufReader, Cursor, Read};
use std::path::Path;

use verifier_core::VerificationResult;

use crate::cli::{Cli, STDIN};

/// Verifies one input and drops the fields the user asked to leave out.
/// Derived context is computed before anything is dropped.
pub fn verify_one(path: &Path, cli: &Cli) -> Result<VerificationResult, String>
{
    let mut result = verify_input(path).map_err(|e| format!("{}: {}", path.display(), e))?;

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

fn verify_input(path: &Path) -> io::Result<VerificationResult>
{
    if path != Path::new(STDIN)
    {
        return verifier_core::verify_media(BufReader::new(File::open(path)?));
    }

    // The verifier moves back and forth in a file, which a pipe can't do.
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes)?;
    verifier_core::verify_media(Cursor::new(bytes))
}
