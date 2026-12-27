// verifier-cli/src/summary.rs

use std::fmt;

use verifier_core::VerificationStatus;

/// How many files ended with each status.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary
{
    intact: usize,
    tampered: usize,
    unsigned: usize,
    unverifiable: usize,
    unsupported: usize,
}

impl Summary
{
    pub fn count(&mut self, status: &VerificationStatus)
    {
        let counter = match status
        {
            VerificationStatus::VerifiedIntact => &mut self.intact,
            VerificationStatus::Tampered => &mut self.tampered,
            VerificationStatus::Unsigned => &mut self.unsigned,
            VerificationStatus::Unverifiable => &mut self.unverifiable,
            VerificationStatus::Unsupported => &mut self.unsupported,
        };
        *counter += 1;
    }

    fn total(&self) -> usize
    {
        self.intact + self.tampered + self.unsigned + self.unverifiable + self.unsupported
    }
}

impl fmt::Display for Summary
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result
    {
        let total = self.total();
        let counts = [
            (self.tampered, "tampered"),
            (self.unverifiable, "unverifiable"),
            (self.unsupported, "unsupported"),
            (self.unsigned, "unsigned"),
            (self.intact, "verified intact"),
        ];
        let parts: Vec<String> = counts.iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, label)| format!("{} {}", count, label))
            .collect();

        write!(f, "{} {} checked", total, if total == 1 { "file" } else { "files" })?;

        if !parts.is_empty()
        {
            write!(f, ": {}", parts.join(", "))?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn lists_only_statuses_that_occurred()
    {
        let mut summary = Summary::default();
        assert_eq!(summary.to_string(), "0 files checked");

        summary.count(&VerificationStatus::VerifiedIntact);
        assert_eq!(summary.to_string(), "1 file checked: 1 verified intact");

        summary.count(&VerificationStatus::Tampered);
        summary.count(&VerificationStatus::VerifiedIntact);
        assert_eq!(summary.to_string(), "3 files checked: 1 tampered, 2 verified intact");
    }
}
