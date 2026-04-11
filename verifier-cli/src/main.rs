// verifier-cli/src/main.rs

mod io;
mod cli;
mod input;
mod exit_codes;
mod verify;
mod human;
mod output;
mod runner;

use clap::Parser;
use std::io::Write;
use std::process::ExitCode;

use crate::cli::Cli;
use crate::exit_codes::{ExitTally, exit_code_runtime_error, finalize_exit_code};

fn main() -> ExitCode
{
    let cli = Cli::parse();

    let out_path = match &cli.out
    {
        None => None,
        Some(None) => Some(std::path::Path::new(".")),
        Some(Some(p)) => Some(p.as_path()),
    };

    let matcher = match crate::input::build_glob_matcher(cli.glob.as_deref())
    {
        Ok(m) => m,
        Err(e) =>
        {
            eprintln!("Error: invalid --glob value: {}", e);
            return ExitCode::from(2);
        }
    };

    let inputs = match crate::input::collect_inputs(&cli.input, cli.recursive, matcher.as_ref())
    {
        Ok(v) => v,
        Err(e) =>
        {
            eprintln!("Error: {}", e);
            return exit_code_runtime_error(0);
        }
    };

    if inputs.is_empty()
    {
        eprintln!("No matching files found.");
        return exit_code_runtime_error(2);
    }

    let mut writer: Box<dyn Write> = match crate::io::open_writer(out_path, cli.format)

    {
        Ok(w) => w,
        Err(e) =>
        {
            eprintln!("Error: {}", e);
            return ExitCode::from(2);
        }
    };

    let mut tally = ExitTally::new(inputs.len());

    if let Err(e) = crate::runner::run(&cli, writer.as_mut(), inputs, &mut tally)
    {
        eprintln!("Error: {}", e);
        return exit_code_runtime_error(0);
    }

    if let Err(e) = writer.flush()
    {
        eprintln!("Error: failed to flush output: {}", e);
        return exit_code_runtime_error(0);
    }

    finalize_exit_code(&tally)
}