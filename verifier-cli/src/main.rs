// verifier-cli/src/main.rs

mod cli;
mod exit_codes;
mod human;
mod input;
mod io;
mod output;
mod runner;
mod sorting;
mod summary;
mod text;
mod verify;

use std::fs;
use std::io::{ErrorKind, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use verifier_core::TrustList;

use crate::cli::{Cli, OutputFormat};
use crate::exit_codes::{Exit, ExitTally};
use crate::human::{Detail, View};
use crate::input::{InputOptions, Inputs};
use crate::io::Output;
use crate::output::Report;
use crate::summary::Summary;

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

    if cli.completions.is_some() || cli.man
    {
        return print_shell_support(&cli).into();
    }

    verify(&cli).unwrap_or_else(|(exit, message)|
    {
        text::print_error(message);
        exit
    }).into()
}

fn verify(cli: &Cli) -> Result<Exit, (Exit, String)>
{
    if cli.reads_stdin() && cli.sort_to.is_some()
    {
        return Err((Exit::Usage, "--sort-to can't be used when reading from standard input".to_string()));
    }

    let trust_list = cli.trust_list.as_deref().map(read_trust_list).transpose()?;
    let mut tally = ExitTally::default();
    let inputs = find_inputs(cli)?;

    for error in &inputs.errors
    {
        text::print_error(error);
        tally.observe_input_error();
    }

    if inputs.files.is_empty()
    {
        // A missing file already has its own error; a scanned directory still needs a result.
        if inputs.errors.is_empty() || scans_directory(cli)
        {
            eprintln!("{}", no_files_message(cli));
        }
        return Ok(Exit::NoInput);
    }

    let format = cli.output_format(std::io::stdout().is_terminal());
    let output = io::open_output(cli, format).map_err(|e| (Exit::CantCreate, e))?;

    if let Some(base_dir) = &cli.sort_to
    {
        let filled = sorting::prepare_base_dir(base_dir).map_err(|e| (Exit::CantCreate, e))?;
        for status_dir in filled
        {
            text::print_warning(format!(
                "{} already has files. They stay there and are not checked in this run.",
                status_dir.display()
            ));
        }
    }

    match write_report(cli, format, inputs, trust_list.as_ref(), output, &mut tally)
    {
        Ok(()) => Ok(tally.exit()),

        // The reader closed the pipe, as `| head` does. There is no one left to tell.
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(Exit::IoError),
        Err(e) => Err((Exit::IoError, format!("failed to write output: {}", e))),
    }
}

fn read_trust_list(path: &Path) -> Result<TrustList, (Exit, String)>
{
    let pem = fs::read(path)
        .map_err(|e| (Exit::NoInput, format!("can't read trust list {}: {}", path.display(), e)))?;

    TrustList::from_pem(&pem)
        .map_err(|e| (Exit::Usage, format!("invalid trust list {}: {}", path.display(), e)))
}

fn find_inputs(cli: &Cli) -> Result<Inputs, (Exit, String)>
{
    let matcher = input::build_matcher(cli.glob.as_deref())
        .map_err(|e| (Exit::Usage, format!("invalid --glob value: {}", e)))?;
    let excluded = input::build_matcher(cli.exclude.as_deref())
        .map_err(|e| (Exit::Usage, format!("invalid --exclude value: {}", e)))?;
    let skipped_dirs = cli.sort_to.as_deref().map(sorting::existing_status_dirs).unwrap_or_default();

    Ok(input::collect_inputs(&cli.inputs, &InputOptions
    {
        recursive: cli.recursive,
        matcher: matcher.as_ref(),
        excluded: excluded.as_ref(),
        skipped_dirs: &skipped_dirs,
    }))
}

fn write_report(
    cli: &Cli,
    format: OutputFormat,
    inputs: Inputs,
    trust_list: Option<&TrustList>,
    output: Output,
    tally: &mut ExitTally,
) -> std::io::Result<()>
{
    let is_batch = inputs.files.len() > 1;
    let detail = match (cli.verbose, is_batch)
    {
        (true, _) => Detail::Full,
        (false, true) => Detail::Brief,
        (false, false) => Detail::Explained,
    };

    let mut report = Report::new(output.writer, format, View { detail, has_trust_list: trust_list.is_some() });
    let mut summary = Summary::default();

    runner::run(cli, inputs.files, trust_list, &mut report, &mut summary, tally)?;

    let summary = is_batch.then(|| summary.to_string());
    report.finish(summary.as_deref())?;

    // People watching a terminal also see how a run that printed JSON or saved a file went.
    let already_shown = format == OutputFormat::Human && output.path.is_none();
    if !cli.quiet && !already_shown && std::io::stderr().is_terminal()
    {
        print_run_notes(summary.as_deref(), output.path.as_deref());
    }

    Ok(())
}

fn print_run_notes(summary: Option<&str>, report_path: Option<&Path>)
{
    if let Some(summary) = summary
    {
        eprintln!("{}", summary);
    }

    if let Some(path) = report_path
    {
        eprintln!("Report saved to {}", path.display());
    }
}

fn scans_directory(cli: &Cli) -> bool
{
    cli.inputs.iter().any(|input| input.is_dir())
}

fn no_files_message(cli: &Cli) -> &'static str
{
    if !cli.recursive && scans_directory(cli)
    {
        return "No matching files found. Add --recursive to include subdirectories.";
    }

    "No matching files found."
}

/// Completion scripts and the manual page, for packages such as Homebrew to install.
fn print_shell_support(cli: &Cli) -> Exit
{
    let mut command = Cli::command();
    let mut text = Vec::new();

    let rendered = match cli.completions
    {
        Some(shell) =>
        {
            clap_complete::generate(shell, &mut command, "calverify", &mut text);
            Ok(())
        }
        None => clap_mangen::Man::new(command).render(&mut text),
    };

    match rendered.and_then(|_| std::io::stdout().write_all(&text))
    {
        Ok(()) => Exit::Clean,
        Err(_) => Exit::IoError,
    }
}
