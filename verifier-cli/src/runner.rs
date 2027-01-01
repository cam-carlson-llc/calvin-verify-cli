// verifier-cli/src/runner.rs

use std::io;
use std::path::PathBuf;

use verifier_core::TrustList;

use crate::cli::Cli;
use crate::exit_codes::ExitTally;
use crate::output::Report;
use crate::sorting;
use crate::summary::Summary;
use crate::text;
use crate::verify;

/// Verifies every file, reporting each one before moving to the next. Problems with a
/// single file are noted and skipped; an error means the report can't be written.
pub fn run(
    cli: &Cli,
    files: Vec<PathBuf>,
    trust_list: Option<&TrustList>,
    report: &mut Report,
    summary: &mut Summary,
    tally: &mut ExitTally,
) -> io::Result<()>
{
    for path in files
    {
        let result = match verify::verify_one(&path, cli, trust_list)
        {
            Ok(result) => result,
            Err(e) =>
            {
                text::print_error(e);
                tally.observe_input_error();
                continue;
            }
        };

        tally.observe_result(&result.status);
        summary.count(&result.status);

        if let Some(base_dir) = &cli.sort_to
            && let Err(e) = sorting::copy_to_sorted_dir(&path, base_dir, &result.status)
        {
            text::print_error(e);
            tally.observe_output_error();
        }

        if cli.reports(&result.status)
        {
            report.add(path.to_string_lossy().into_owned(), result)?;
        }
    }

    Ok(())
}
