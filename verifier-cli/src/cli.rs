// verifier-cli/src/cli.rs

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "calverify",
    about = "Verify C2PA integrity for a single media file or batch-verify a directory",
    version
)]
pub struct Cli
{
    /// File or directory to verify
    pub input: PathBuf,

    /// Recurse into subdirectories (when input is a directory)
    #[arg(short = 'R', long)]
    pub recursive: bool,

    /// Glob pattern filter (only applied to supported media candidates)
    /// Examples:
    ///   --glob '*.jpg'
    ///   --glob '**/*.{jpg,jpeg,png}'
    ///   --glob '*.jpg,**/*.png'   (comma-separated)
    #[arg(long)]
    pub glob: Option<String>,

    /// Strip manifest_json from output (keeps status/reason/etc.)
    #[arg(long)]
    pub no_manifest: bool,

    /// Strip assertions from output (verbatim active-manifest assertions; other context is kept)
    #[arg(long)]
    pub no_assertions: bool,

    /// Strip the signer's certificate chain from output (other context is kept)
    #[arg(long)]
    pub no_certificates: bool,

    /// Output format
    #[arg(long, value_enum, default_value_t = OutputFormat::JsonPretty)]
    pub format: OutputFormat,

    /// Write output to a file (otherwise prints to stdout)
    #[arg(short, long, num_args = 0..=1, value_name = "PATH")]
    pub out: Option<Option<PathBuf>>,

    /// Copy input files into status-based folders under this directory
    ///
    /// Creates the directory if it does not exist.
    /// Files are copied (not moved) into:
    ///   verified_intact/
    ///   tampered/
    ///   unsigned/
    ///   unverifiable/
    ///   unsupported/
    #[arg(long, value_name = "DIR")]
    pub sort_to: Option<PathBuf>,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum OutputFormat
{
    #[value(name = "json-pretty")]
    JsonPretty,

    #[value(name = "json")]
    Json,

    /// One JSON object per line (stream-friendly)
    #[value(name = "jsonl")]
    Jsonl,

    /// Human readable blocks (not stable for machines)
    #[value(name = "human")]
    Human,
}