// verifier-cli/src/sorting.rs

use std::fs;
use std::path::{Path, PathBuf};

use verifier_core::VerificationStatus;

const STATUSES: [VerificationStatus; 5] = [
    VerificationStatus::VerifiedIntact,
    VerificationStatus::Tampered,
    VerificationStatus::Unsigned,
    VerificationStatus::Unverifiable,
    VerificationStatus::Unsupported,
];

fn status_dir_name(status: &VerificationStatus) -> &'static str
{
    match status
    {
        VerificationStatus::VerifiedIntact => "verified_intact",
        VerificationStatus::Tampered => "tampered",
        VerificationStatus::Unsigned => "unsigned",
        VerificationStatus::Unverifiable => "unverifiable",
        VerificationStatus::Unsupported => "unsupported",
    }
}

/// The status folders that already exist under `base_dir`, as absolute paths.
pub fn existing_status_dirs(base_dir: &Path) -> Vec<PathBuf>
{
    STATUSES.iter()
        .filter_map(|status| fs::canonicalize(base_dir.join(status_dir_name(status))).ok())
        .collect()
}

pub fn ensure_sort_base_dir(base_dir: &Path) -> Result<(), String>
{
    if base_dir.exists()
    {
        if !base_dir.is_dir()
        {
            return Err(format!(
                "'{}' exists but is not a directory",
                base_dir.display()
            ));
        }

        return Ok(());
    }

    fs::create_dir_all(base_dir).map_err(|e|
    {
        format!(
            "failed to create sort output directory '{}': {}",
            base_dir.display(),
            e
        )
    })
}

pub fn copy_to_sorted_dir(
    src: &Path,
    base_dir: &Path,
    status: &VerificationStatus,
) -> Result<(), String>
{
    let status_dir = base_dir.join(status_dir_name(status));

    fs::create_dir_all(&status_dir).map_err(|e|
    {
        format!(
            "failed to create status directory '{}': {}",
            status_dir.display(),
            e
        )
    })?;

    let file_name = src.file_name().ok_or_else(||
    {
        format!("invalid filename for '{}'", src.display())
    })?;

    let mut dest_path = status_dir.join(file_name);

    if dest_path.exists()
    {
        dest_path = uniquify_path(&status_dir, src)?;
    }

    fs::copy(src, &dest_path).map_err(|e|
    {
        format!(
            "failed to copy '{}' to '{}': {}",
            src.display(),
            dest_path.display(),
            e
        )
    })?;

    Ok(())
}

fn uniquify_path(dest_dir: &Path, src: &Path) -> Result<PathBuf, String>
{
    let stem = src.file_stem().and_then(|s| s.to_str()).ok_or_else(||
    {
        format!("invalid file stem for '{}'", src.display())
    })?;

    let ext = src.extension().and_then(|e| e.to_str());

    let mut counter = 1;

    loop
    {
        let candidate_name = match ext
        {
            Some(ext) if !ext.is_empty() => format!("{}-{}.{}", stem, counter, ext),
            _ => format!("{}-{}", stem, counter),
        };

        let candidate = dest_dir.join(candidate_name);

        if !candidate.exists()
        {
            return Ok(candidate);
        }

        counter += 1;
    }
}
