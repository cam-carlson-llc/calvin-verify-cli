// verifier-cli/src/output.rs

use std::io::Write;
use serde::Serialize;

use crate::cli::OutputFormat;
use verifier_core::VerificationResult;

#[derive(Serialize)]
pub struct FileRecord
{
    pub path: String,

    #[serde(flatten)]
    pub result: VerificationResult,
}

pub fn build_record(path: String, result: VerificationResult) -> FileRecord
{
    FileRecord
    {
        path,
        result,
    }
}

pub fn write_jsonl_record(
    writer: &mut dyn Write,
    record: &FileRecord,
    source_path: &str,
) -> Result<(), String>
{
    let line = serde_json::to_string(record)
        .map_err(|e| format!("{}: failed to serialize JSONL row: {}", source_path, e))?;

    writeln!(writer, "{}", line)
        .map_err(|e| format!("{}: failed to write output: {}", source_path, e))?;

    Ok(())
}

pub fn write_json_array(
    writer: &mut dyn Write,
    records: &[FileRecord],
    format: OutputFormat,
) -> Result<(), String>
{
    let out = match format
    {
        OutputFormat::JsonPretty =>
        {
            serde_json::to_string_pretty(records)
                .map_err(|e| format!("failed to serialize output: {}", e))?
        }

        OutputFormat::Json =>
        {
            serde_json::to_string(records)
                .map_err(|e| format!("failed to serialize output: {}", e))?
        }

        OutputFormat::Jsonl | OutputFormat::Human =>
        {
            return Err("write_json_array called with non-array format".to_string());
        }
    };

    writeln!(writer, "{}", out)
        .map_err(|e| format!("failed to write output: {}", e))?;

    Ok(())
}
