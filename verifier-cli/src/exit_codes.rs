// verifier-cli/src/exit_codes.rs
use std::process::ExitCode;

use verifier_core::VerificationStatus;

/*
EXIT CODE CONTRACT (MVP)

Single file:
  0 = VERIFIED_INTACT or UNSIGNED (no integrity failures)
  1 = UNVERIFIABLE or UNSUPPORTED
  2 = TAMPERED
  3 = CLI/runtime error

Batch (directory/multiple files): XY
  X (severity):
    0 = no integrity failures (only VERIFIED_INTACT / UNSIGNED)
    1 = at least one UNVERIFIABLE/UNSUPPORTED
    2 = at least one TAMPERED
    3 = CLI/runtime error

  Y (composition):
    0 = uniform (all same status) OR X=0 (forced to 0)
    1 = mixed statuses
    2 = empty (no matched files)
    3 = partial errors during processing (read/write/serialize/etc.)

Invariant:
  If X == 0, then Y is forced to 0 for simplicity.
*/

#[derive(Copy, Clone, Debug)]
pub struct ExitTally
{
    matched: usize,

    // status presence (for composition)
    saw_intact: bool,
    saw_unsigned: bool,
    saw_tampered: bool,
    saw_unverifiable_or_unsupported: bool,

    // severity counters
    tampered: usize,
    unverifiable_or_unsupported: usize,

    // operational issues while processing (read errors, serialize errors, write errors)
    pub partial_errors: bool,
}

impl ExitTally
{
    pub fn new(matched: usize) -> Self
    {
        Self
        {
            matched,

            saw_intact: false,
            saw_unsigned: false,
            saw_tampered: false,
            saw_unverifiable_or_unsupported: false,

            tampered: 0,
            unverifiable_or_unsupported: 0,

            partial_errors: false,
        }
    }

    pub fn observe_result(&mut self, status: &VerificationStatus)
    {
        match status
        {
            VerificationStatus::VerifiedIntact =>
            {
                self.saw_intact = true;
            }

            VerificationStatus::Unsigned =>
            {
                self.saw_unsigned = true;
            }

            VerificationStatus::Tampered =>
            {
                self.tampered += 1;
                self.saw_tampered = true;
            }

            VerificationStatus::Unsupported | VerificationStatus::Unverifiable =>
            {
                self.unverifiable_or_unsupported += 1;
                self.saw_unverifiable_or_unsupported = true;
            }
        }
    }

    fn distinct_status_count(&self) -> usize
    {
        let mut n = 0;

        if self.saw_intact { n += 1; }
        if self.saw_unsigned { n += 1; }
        if self.saw_tampered { n += 1; }
        if self.saw_unverifiable_or_unsupported { n += 1; }

        n
    }
}

// X digit: severity class (0/1/2/3)
fn compute_severity_digit(t: &ExitTally) -> u8
{
    if t.tampered > 0
    {
        return 2;
    }

    if t.unverifiable_or_unsupported > 0
    {
        return 1;
    }

    0
}

// Y digit: composition (0/1/2/3)
fn compute_composition_digit(t: &ExitTally) -> u8
{
    if t.matched == 0
    {
        return 2; // empty
    }

    if t.partial_errors
    {
        return 3; // partial
    }

    if t.distinct_status_count() <= 1
    {
        return 0; // uniform
    }

    1 // mixed
}

pub fn finalize_exit_code(t: &ExitTally) -> ExitCode
{
    let x = compute_severity_digit(t);

    // Single-file mode: just the severity digit.
    if t.matched == 1
    {
        return ExitCode::from(x);
    }

    let mut y = compute_composition_digit(t);

    // Invariant: if severity is 0, composition doesn't matter.
    if x == 0
    {
        y = 0;
    }

    ExitCode::from(x * 10 + y)
}

pub fn exit_code_runtime_error(composition_digit: u8) -> ExitCode
{
    ExitCode::from(30 + composition_digit)
}
