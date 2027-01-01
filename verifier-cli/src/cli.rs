// verifier-cli/src/cli.rs

use clap::{Parser, ValueEnum};
use clap_complete::Shell;
use std::path::{Path, PathBuf};

use verifier_core::VerificationStatus;

/// The input that means "read one file from standard input".
pub const STDIN: &str = "-";

const EXAMPLES: &str = "\
Examples:
  calverify photo.jpg                        Check one file
  calverify a.jpg b.png scans/               Check several files and folders
  calverify media/ -R --only tampered        List only the files that failed
  calverify media/ -R --format jsonl > log   Write one JSON result per line
  cat photo.jpg | calverify -                Check piped input

Exit codes: 0 clean, 1 something couldn't be verified, 2 something failed
validation, 64 and above mean the run didn't finish.";

#[derive(Parser, Debug)]
#[command(
    name = "calverify",
    about = "Check the C2PA Content Credentials in media files",
    after_help = EXAMPLES,
    version
)]
pub struct Cli
{
    /// Files or directories to check, or - to read one file from standard input
    #[arg(required = true, value_name = "INPUT")]
    pub inputs: Vec<PathBuf>,

    /// Include files in subdirectories
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Only check files matching these comma-separated patterns, e.g. '*.jpg,*.png'
    ///
    /// A pattern can match the file name or its path inside the scanned directory.
    #[arg(long, value_name = "PATTERNS")]
    pub glob: Option<String>,

    /// Skip files and directories matching these comma-separated patterns, e.g. '*.app,drafts'
    ///
    /// A pattern can match a name or a path inside the scanned directory. Nothing inside a
    /// skipped directory is checked.
    #[arg(long, value_name = "PATTERNS")]
    pub exclude: Option<String>,

    /// Output format [default: human in a terminal, json-pretty otherwise]
    #[arg(long, value_enum)]
    pub format: Option<OutputFormat>,

    /// Show every detail in human output: checks, certificates, identities and history
    #[arg(short, long)]
    pub verbose: bool,

    /// Print no results or summary, only errors and warnings; the exit code gives the outcome
    ///
    /// A report requested with --out is still written.
    #[arg(short, long, conflicts_with = "verbose")]
    pub quiet: bool,

    /// Only report files with these comma-separated statuses
    ///
    /// Every file is still checked, counted in the summary and reflected in the exit code.
    #[arg(long, value_enum, value_delimiter = ',', ignore_case = true, value_name = "STATUS")]
    pub only: Vec<StatusFilter>,

    /// Also show whether each signer is on this list of certificates (a PEM file)
    ///
    /// A signer is on the list if its certificate is listed or was issued by a CA certificate on
    /// it. The list is read from disk, never downloaded. It doesn't change statuses or the exit
    /// code.
    #[arg(long, value_name = "FILE")]
    pub trust_list: Option<PathBuf>,

    /// Leave manifest_json out of JSON output
    #[arg(long)]
    pub no_manifest: bool,

    /// Leave assertions out of JSON output
    #[arg(long)]
    pub no_assertions: bool,

    /// Leave the signer's certificate chain out of the output
    #[arg(long)]
    pub no_certificates: bool,

    /// Write the report to a file; without PATH, to calverify-results.<ext>
    #[arg(short, long, num_args = 0..=1, value_name = "PATH")]
    pub out: Option<Option<PathBuf>>,

    /// Copy each file into a folder named after its status under DIR
    ///
    /// Creates verified_intact/, tampered/, unsigned/, unverifiable/ and unsupported/ as
    /// needed. Originals are never moved or changed. A warning names folders that already have files.
    #[arg(long, value_name = "DIR")]
    pub sort_to: Option<PathBuf>,

    /// Print a completion script for your shell
    #[arg(long, value_enum, value_name = "SHELL", exclusive = true)]
    pub completions: Option<Shell>,

    /// Print the manual page (roff)
    #[arg(long, exclusive = true)]
    pub man: bool,
}

impl Cli
{
    pub fn reads_stdin(&self) -> bool
    {
        self.inputs.iter().any(|input| input == Path::new(STDIN))
    }

    /// An explicit format wins. Otherwise people get text and programs get JSON.
    pub fn output_format(&self, stdout_is_terminal: bool) -> OutputFormat
    {
        let for_reading = self.verbose || (stdout_is_terminal && self.out.is_none());

        self.format.unwrap_or(if for_reading { OutputFormat::Human } else { OutputFormat::JsonPretty })
    }

    pub fn reports(&self, status: &VerificationStatus) -> bool
    {
        self.only.is_empty() || self.only.iter().any(|filter| filter.status() == *status)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat
{
    /// One JSON array, indented
    JsonPretty,

    /// One JSON array, compact
    Json,

    /// One JSON object per line
    Jsonl,

    /// Text for reading; the layout may change between versions
    Human,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum StatusFilter
{
    #[value(alias = "verified-intact")]
    VerifiedIntact,
    Tampered,
    Unsigned,
    Unverifiable,
    Unsupported,
}

impl StatusFilter
{
    fn status(self) -> VerificationStatus
    {
        match self
        {
            StatusFilter::VerifiedIntact => VerificationStatus::VerifiedIntact,
            StatusFilter::Tampered => VerificationStatus::Tampered,
            StatusFilter::Unsigned => VerificationStatus::Unsigned,
            StatusFilter::Unverifiable => VerificationStatus::Unverifiable,
            StatusFilter::Unsupported => VerificationStatus::Unsupported,
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    fn format_for(args: &[&str], stdout_is_terminal: bool) -> OutputFormat
    {
        Cli::parse_from([&["calverify", "photo.jpg"], args].concat()).output_format(stdout_is_terminal)
    }

    #[test]
    fn terminals_get_text_and_programs_get_json()
    {
        assert_eq!(format_for(&[], true), OutputFormat::Human);
        assert_eq!(format_for(&[], false), OutputFormat::JsonPretty);
        assert_eq!(format_for(&["--out"], true), OutputFormat::JsonPretty);
        assert_eq!(format_for(&["--verbose"], false), OutputFormat::Human);
        assert_eq!(format_for(&["--format", "jsonl"], true), OutputFormat::Jsonl);
    }
}
