// verifier-cli/src/inputs.rs

use globset::{Glob, GlobSet, GlobSetBuilder};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn build_glob_matcher(glob: Option<&str>) -> Result<Option<GlobSet>, String>
{
    let Some(patterns) = glob else
    {
        return Ok(None);
    };

    let mut builder = GlobSetBuilder::new();

    // Allow comma-separated patterns for convenience:
    // --glob '*.jpg,**/*.png'
    for raw in patterns.split(',').map(|s| s.trim()).filter(|s| !s.is_empty())
    {
        let g = Glob::new(raw).map_err(|e| e.to_string())?;
        builder.add(g);
    }

    let set = builder.build().map_err(|e| e.to_string())?;
    Ok(Some(set))
}

pub fn collect_inputs(
    input: &Path,
    recursive: bool,
    matcher: Option<&GlobSet>,
) -> Result<Vec<PathBuf>, String>
{
    let meta = fs::metadata(input)
        .map_err(|e| format!("failed to stat '{}': {}", input.display(), e))?;

    if meta.is_file()
    {
        return Ok(if is_candidate(input, matcher)
        {
            vec![input.to_path_buf()]
        }
        else
        {
            vec![]
        });
    }

    if !meta.is_dir()
    {
        return Err(format!("'{}' is not a file or directory", input.display()));
    }

    let max_depth = if recursive { usize::MAX } else { 1 };

    let mut out = Vec::new();

    for entry in WalkDir::new(input).max_depth(max_depth)
    {
        let entry = entry.map_err(|e| format!("walk error: {}", e))?;

        if !entry.file_type().is_file()
        {
            continue;
        }

        let p = entry.path();

        if is_candidate(p, matcher)
        {
            out.push(p.to_path_buf());
        }
    }

    out.sort();
    Ok(out)
}

fn is_candidate(path: &Path, matcher: Option<&GlobSet>) -> bool
{
    if !is_supported_image_ext(path)
    {
        return false;
    }

    match matcher
    {
        Some(m) => m.is_match(path.to_string_lossy().as_ref()),
        None => true,
    }
}

fn is_supported_image_ext(path: &Path) -> bool
{
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else
    {
        return false;
    };

    match ext.to_ascii_lowercase().as_str()
    {
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "tif" | "tiff" | "wav" | "pdf" => true,
        _ => false,
    }
}
