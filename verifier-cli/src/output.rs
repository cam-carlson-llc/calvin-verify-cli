// verifier-cli/src/output.rs

use std::io::{self, Write};

use serde::Serialize;

use crate::cli::OutputFormat;
use crate::human::{self, View};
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
    view: View,
    records: Vec<FileRecord>,
}

impl Report
{
    pub fn new(writer: Box<dyn Write>, format: OutputFormat, view: View) -> Self
    {
        Report { writer, format, view, records: Vec::new() }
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
                writeln!(self.writer, "{}", escape_controls(&serde_json::to_string(&FileRecord { path, result })?))?;
            }

            OutputFormat::Human => human::write_result(&mut self.writer, &path, &result, self.view)?,
        }

        // Each result is visible as soon as it is ready.
        self.writer.flush()
    }

    /// `summary` is only part of human output, so JSON stays parseable.
    pub fn finish(mut self, summary: Option<&str>) -> io::Result<()>
    {
        match (self.format, summary)
        {
            (OutputFormat::JsonPretty, _) => self.writer.write_all(escape_controls(&serde_json::to_string_pretty(&self.records)?).as_bytes())?,
            (OutputFormat::Json, _) => self.writer.write_all(escape_controls(&serde_json::to_string(&self.records)?).as_bytes())?,
            (OutputFormat::Human, Some(summary)) => write!(self.writer, "\n{}", summary)?,
            _ => return self.writer.flush(),
        }

        writeln!(self.writer)?;
        self.writer.flush()
    }
}

/// serde_json writes U+007F to U+009F as they are, and some terminals treat those as commands.
/// They can only appear inside strings, where an escape means the same character.
fn escape_controls(json: &str) -> String
{
    let mut escaped = String::with_capacity(json.len());

    for c in json.chars()
    {
        match c
        {
            '\u{7f}'..='\u{9f}' => escaped.push_str(&format!("\\u{:04x}", c as u32)),
            _ => escaped.push(c),
        }
    }

    escaped
}

#[cfg(test)]
mod tests
{
    use super::escape_controls;

    #[test]
    fn escaped_control_characters_keep_their_meaning()
    {
        let json = serde_json::to_string("a\u{9b}31m\u{7f}é").unwrap();
        let escaped = escape_controls(&json);

        assert_eq!(escaped, r#""a\u009b31m\u007fé""#);
        assert_eq!(serde_json::from_str::<String>(&escaped).unwrap(), "a\u{9b}31m\u{7f}é");
    }
}
