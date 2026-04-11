// verifier-cli/src/io.rs

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::cli::OutputFormat;

pub fn open_writer(
    out: Option<&Path>,
    format: OutputFormat,
) -> Result<Box<dyn Write>, String>
{
    let Some(path) = out else
    {
        return Ok(Box::new(io::BufWriter::new(io::stdout())));
    };

    let (resolved, auto_generated) = resolve_output_path(path, format)?;

    if let Some(parent) = resolved.parent()
    {
        fs::create_dir_all(parent).map_err(|e|
        {
            format!(
                "failed to create output directory '{}': {}",
                parent.display(),
                e
            )
        })?;
    }

    if resolved.exists() && !auto_generated
    {
        return Err(format!(
            "output file '{}' already exists; refusing to overwrite",
            resolved.display()
        ));
    }

    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&resolved)
        .map_err(|e|
        {
            format!(
                "failed to create output file '{}': {}",
                resolved.display(),
                e
            )
        })?;

    Ok(Box::new(io::BufWriter::new(file)))
}

fn resolve_output_path(path: &Path, format: OutputFormat) -> Result<(PathBuf, bool), String>
{
    let ext = default_extension(format);

    // Case 1: existing directory → generate default filename
    if path.exists() && path.is_dir()
    {
        let file = unique_in_dir(path, "calverify-results", ext)?;
        return Ok((file, true)); // true = auto-generated
    }

    // Case 2: ends with slash → treat as directory intent
    if path.to_string_lossy().ends_with('/')
    {
        let dir = path;
        fs::create_dir_all(dir).map_err(|e|
        {
            format!(
                "failed to create output directory '{}': {}",
                dir.display(),
                e
            )
        })?;

        let file = unique_in_dir(dir, "calverify-results", ext)?;
        return Ok((file, true));
    }

    // Case 3: explicit filename
    if has_extension(path)
    {
        return Ok((path.to_path_buf(), false));
    }

    // Case 4: filename stem → append extension
    Ok((path.with_extension(ext), false))
}

fn unique_in_dir(dir: &Path, base: &str, ext: &str) -> Result<PathBuf, String>
{
    let mut i = 0;

    loop
    {
        let filename = if i == 0
        {
            format!("{}.{}", base, ext)
        }
        else
        {
            format!("{}-{}.{}", base, i, ext)
        };

        let candidate = dir.join(filename);

        if !candidate.exists()
        {
            return Ok(candidate);
        }

        i += 1;

        if i > 10_000
        {
            return Err("too many existing files to generate unique output name".to_string());
        }
    }
}

fn has_extension(path: &Path) -> bool
{
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| !e.is_empty())
        .unwrap_or(false)
}

fn default_extension(format: OutputFormat) -> &'static str
{
    match format
    {
        OutputFormat::JsonPretty | OutputFormat::Json => "json",
        OutputFormat::Jsonl => "jsonl",
        OutputFormat::Human => "txt",
    }
}