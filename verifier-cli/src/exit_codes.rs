// verifier-cli/src/exit_codes.rs
use std::process::ExitCode;

use verifier_core::VerificationStatus;

/*
EXIT CODE CONTRACT

One code means one thing, for a single file or a whole batch. A batch reports
its worst outcome, and a tool error outranks any verification result, so an
incomplete run can never look clean.

Verification results (every input was read and every output written):
  0 = only VERIFIED_INTACT or UNSIGNED
  1 = at least one UNVERIFIABLE or UNSUPPORTED, none TAMPERED
  2 = at least one TAMPERED

Tool errors (values from BSD sysexits.h):
  64 EX_USAGE     invalid arguments (unknown option, invalid --glob, unusable --trust-list)
  66 EX_NOINPUT   input or trust list missing or unreadable, or no files matched
  73 EX_CANTCREAT report or --sort-to directory could not be created
  74 EX_IOERR     writing the report or copying a file failed mid-run
*/

// Declared in ascending order, so the derived ordering ranks outcomes by severity.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exit
{
    Clean = 0,
    Unverified = 1,
    Tampered = 2,
    Usage = 64,
    NoInput = 66,
    CantCreate = 73,
    IoError = 74,
}

impl From<Exit> for ExitCode
{
    fn from(exit: Exit) -> Self
    {
        ExitCode::from(exit as u8)
    }
}

/// Collects what happened across a run so the final code reflects the worst of it.
#[derive(Copy, Clone, Debug, Default)]
pub struct ExitTally
{
    worst_result: Option<Exit>,
    input_errors: bool,
    output_errors: bool,
}

impl ExitTally
{
    pub fn observe_result(&mut self, status: &VerificationStatus)
    {
        let exit = match status
        {
            VerificationStatus::VerifiedIntact | VerificationStatus::Unsigned => Exit::Clean,
            VerificationStatus::Unverifiable | VerificationStatus::Unsupported => Exit::Unverified,
            VerificationStatus::Tampered => Exit::Tampered,
        };

        self.worst_result = self.worst_result.max(Some(exit));
    }

    /// An input file could not be read, so it has no result.
    pub fn observe_input_error(&mut self)
    {
        self.input_errors = true;
    }

    /// The report or a sorted copy could not be written.
    pub fn observe_output_error(&mut self)
    {
        self.output_errors = true;
    }

    pub fn exit(&self) -> Exit
    {
        if self.output_errors
        {
            return Exit::IoError;
        }

        if self.input_errors
        {
            return Exit::NoInput;
        }

        self.worst_result.unwrap_or(Exit::NoInput)
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    fn tally_of(statuses: &[VerificationStatus]) -> ExitTally
    {
        let mut tally = ExitTally::default();
        statuses.iter().for_each(|s| tally.observe_result(s));
        tally
    }

    #[test]
    fn worst_result_wins()
    {
        use VerificationStatus::*;

        assert_eq!(tally_of(&[VerifiedIntact, Unsigned]).exit(), Exit::Clean);
        assert_eq!(tally_of(&[VerifiedIntact, Unverifiable]).exit(), Exit::Unverified);
        assert_eq!(tally_of(&[Unsupported, Tampered, Unsigned]).exit(), Exit::Tampered);
        assert_eq!(tally_of(&[Tampered, VerifiedIntact]).exit(), Exit::Tampered);
    }

    #[test]
    fn single_file_and_batch_share_codes()
    {
        use VerificationStatus::*;

        assert_eq!(tally_of(&[Tampered]).exit(), tally_of(&[Tampered, Tampered]).exit());
        assert_eq!(tally_of(&[Unverifiable]).exit(), tally_of(&[Unverifiable, Unsigned]).exit());
    }

    #[test]
    fn tool_errors_outrank_results()
    {
        let mut tally = tally_of(&[VerificationStatus::Tampered]);
        tally.observe_input_error();
        assert_eq!(tally.exit(), Exit::NoInput);

        tally.observe_output_error();
        assert_eq!(tally.exit(), Exit::IoError);
    }

    #[test]
    fn unreadable_file_alone_is_not_clean()
    {
        let mut tally = tally_of(&[VerificationStatus::Unsigned]);
        tally.observe_input_error();
        assert_eq!(tally.exit(), Exit::NoInput);
    }

    #[test]
    fn nothing_observed_is_no_input()
    {
        assert_eq!(ExitTally::default().exit(), Exit::NoInput);
    }
}
