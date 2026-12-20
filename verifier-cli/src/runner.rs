// verifier-cli/src/runner.rs

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::cli::{Cli, OutputFormat};
use crate::exit_codes::ExitTally;

use verifier_core::VerificationStatus;

pub fn run(
    cli: &Cli,
    writer: &mut dyn Write,
    inputs: Vec<PathBuf>,
    tally: &mut ExitTally,
) -> Result<(), String>
{
    match cli.format
    {
        OutputFormat::Jsonl =>
            run_per_file(cli, writer, inputs, tally, write_one_jsonl),

        OutputFormat::Human =>
            run_per_file(cli, writer, inputs, tally, write_one_human),

        OutputFormat::JsonPretty | OutputFormat::Json =>
            run_json_array(cli, writer, inputs, tally),
    }
}

fn run_per_file<F>(
    cli: &Cli,
    writer: &mut dyn Write,
    inputs: Vec<PathBuf>,
    tally: &mut ExitTally,
    mut emit: F,
) -> Result<(), String>
where
    F: FnMut(&mut dyn Write, &str, verifier_core::VerificationResult) -> Result<(), String>,
{
    for path in inputs
    {
        let p = path.to_string_lossy().to_string();

        match crate::verify::verify_one(&path, &strip(cli))
        {
            Ok(result) =>
            {
                tally.observe_result(&result.status);

                if let Some(base_dir) = &cli.sort_to
                {
                    if let Err(e) = copy_to_sorted_dir(&path, base_dir, &result.status)
                    {
                        eprintln!("Error: {}: {}", p, e);
                        tally.observe_output_error();
                    }
                }

                if let Err(e) = emit(writer, &p, result)
                {
                    eprintln!("Error: {}", e);
                    tally.observe_output_error();
                }
            }

            Err(e) =>
            {
                eprintln!("Error: {}", e);
                tally.observe_input_error();
            }
        }
    }

    Ok(())
}

fn write_one_jsonl(
    writer: &mut dyn Write,
    path: &str,
    result: verifier_core::VerificationResult,
) -> Result<(), String>
{
    let record = crate::output::build_record(path.to_string(), result);
    crate::output::write_jsonl_record(writer, &record, path)
}

fn write_one_human(
    writer: &mut dyn Write,
    path: &str,
    result: verifier_core::VerificationResult,
) -> Result<(), String>
{
    crate::human::write_human_block(writer, path, &result)
        .map_err(|e| format!("{}: failed to write human output: {}", path, e))
}

fn run_json_array(
    cli: &Cli,
    writer: &mut dyn Write,
    inputs: Vec<PathBuf>,
    tally: &mut ExitTally,
) -> Result<(), String>
{
    let mut results: Vec<crate::output::FileRecord> = Vec::with_capacity(inputs.len());

    for path in inputs
    {
        let p = path.to_string_lossy().to_string();

        match crate::verify::verify_one(&path, &strip(cli))
        {
            Ok(result) =>
            {
                tally.observe_result(&result.status);

                if let Some(base_dir) = &cli.sort_to
                {
                    if let Err(e) = copy_to_sorted_dir(&path, base_dir, &result.status)
                    {
                        eprintln!("Error: {}: {}", p, e);
                        tally.observe_output_error();
                    }
                }

                results.push(crate::output::build_record(p, result));
            }

            Err(e) =>
            {
                eprintln!("Error: {}", e);
                tally.observe_input_error();
            }
        }
    }

    crate::output::write_json_array(writer, &results, cli.format)?;
    Ok(())
}

fn strip(cli: &Cli) -> crate::verify::Strip
{
    crate::verify::Strip
    {
        manifest: cli.no_manifest,
        assertions: cli.no_assertions,
        certificates: cli.no_certificates,
    }
}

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

fn copy_to_sorted_dir(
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