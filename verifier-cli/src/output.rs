// verifier-cli/src/output.rs

use std::io::{self, Write};

use serde::Serialize;

use crate::cli::OutputFormat;
use crate::human::{self, Detail};
use verifier_core::VerificationResult;

#[derive(Serialize)]
struct FileRecord
{
    path: String,

    #[serde(flatten)]
    result: VerificationResult,
}

/// Writes results in the chosen format. JSON arrays are written once, by `finish`.
pub struct Report
{
    writer: Box<dyn Write>,
    format: OutputFormat,
    detail: Detail,
    records: Vec<FileRecord>,
}

impl Report
{
    pub fn new(writer: Box<dyn Write>, format: OutputFormat, detail: Detail) -> Self
    {
        Report { writer, format, detail, records: Vec::new() }
    }

    pub fn add(&mut self, path: String, result: VerificationResult) -> io::Result<()>
    {
        match self.format
        {
            OutputFormat::JsonPretty | OutputFormat::Json =>
            {
                self.records.push(FileRecord { path, result });
                return Ok(());
            }

            OutputFormat::Jsonl =>
            {
                serde_json::to_writer(&mut self.writer, &FileRecord { path, result })?;
                writeln!(self.writer)?;
            }

            OutputFormat::Human => human::write_result(&mut self.writer, &path, &result, self.detail)?,
        }

        // Each result is visible as soon as it is ready.
        self.writer.flush()
    }

    /// `summary` is only part of human output, so JSON stays parseable.
    pub fn finish(mut self, summary: Option<&str>) -> io::Result<()>
    {
        match (self.format, summary)
        {
            (OutputFormat::JsonPretty, _) => serde_json::to_writer_pretty(&mut self.writer, &self.records)?,
            (OutputFormat::Json, _) => serde_json::to_writer(&mut self.writer, &self.records)?,
            (OutputFormat::Human, Some(summary)) => write!(self.writer, "\n{}", summary)?,
            _ => return self.writer.flush(),
        }

        writeln!(self.writer)?;
        self.writer.flush()
    }
}
