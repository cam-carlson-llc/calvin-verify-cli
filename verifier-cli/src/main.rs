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
use crate::exit_codes::{Exit, ExitTally};

fn main() -> ExitCode
{
    let cli = match Cli::try_parse()
    {
        Ok(cli) => cli,
        // --help and --version also arrive here and exit successfully.
        Err(e) if !e.use_stderr() => e.exit(),
        Err(e) =>
        {
            let _ = e.print();
            return Exit::Usage.into();
        }
    };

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
            return Exit::Usage.into();
        }
    };

    let inputs = match crate::input::collect_inputs(&cli.input, cli.recursive, matcher.as_ref())
    {
        Ok(v) => v,
        Err(e) =>
        {
            eprintln!("Error: {}", e);
            return Exit::NoInput.into();
        }
    };

    if inputs.is_empty()
    {
        eprintln!("No matching files found.");
        return Exit::NoInput.into();
    }

    let mut writer: Box<dyn Write> = match crate::io::open_writer(out_path, cli.format)
    {
        Ok(w) => w,
        Err(e) =>
        {
            eprintln!("Error: {}", e);
            return Exit::CantCreate.into();
        }
    };

    if let Some(base_dir) = &cli.sort_to
    {
        if let Err(e) = crate::runner::ensure_sort_base_dir(base_dir)
        {
            eprintln!("Error: {}", e);
            return Exit::CantCreate.into();
        }
    }

    let mut tally = ExitTally::default();

    if let Err(e) = crate::runner::run(&cli, writer.as_mut(), inputs, &mut tally)
    {
        eprintln!("Error: {}", e);
        return Exit::IoError.into();
    }

    if let Err(e) = writer.flush()
    {
        eprintln!("Error: failed to flush output: {}", e);
        return Exit::IoError.into();
    }

    tally.exit().into()
}